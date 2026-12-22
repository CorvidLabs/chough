//! Algorand-native Ed25519 and hybrid post-quantum (`ed25519+ml-dsa-65`) identities,
//! delegated capability chains (`corvid-cap/v1` and `corvid-cap/v2`),
//! Algorand MainNet anchor notes (`corvid-attest/v1` and `corvid-attest/v2`),
//! detached hardware-wallet signing (`--prepare` / `attach-sig`),
//! and tamper-checked commit attestations (`refs/notes/attest`)
//! (REQ-cli-091, REQ-records-018).

use anyhow::{Context, Result, anyhow, bail};
use argon2::Argon2;
use chacha20poly1305::{
    ChaCha20Poly1305, KeyInit, Nonce,
    aead::{Aead, Payload},
};
use clap::Subcommand;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use ml_dsa::{
    EncodedSignature as MlDsaEncodedSig, EncodedVerifyingKey as MlDsaEncodedVk, Keypair as _,
    MlDsa65, Seed as MlDsaSeed, Signature as MlDsaSignature, SigningKey as MlDsaSigningKey,
    VerifyingKey as MlDsaVerifyingKey,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256, Sha512_256};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const BASE32_ALPHABET: &[u8; 32] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
const BASE64URL_ALPHABET: &[u8; 64] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
const PQ_DOMAIN_CAP_V2: &[u8] = b"corvid-cap/v2";
const PQ_DOMAIN_COMMIT: &[u8] = b"corvid-attest-commit/v2";

#[derive(Subcommand)]
pub(super) enum AttestCommand {
    /// Generate an Ed25519 or hybrid `ed25519+ml-dsa-65` keypair with a 58-character Algorand address.
    Keygen {
        /// Where to write the private key file (mode 0600 on Unix).
        #[arg(long)]
        key: PathBuf,
        /// Optional human or agent label stored in the key file.
        #[arg(long, default_value = "")]
        label: String,
        /// Key algorithm suite: `ed25519` (default) or `ed25519+ml-dsa-65` (FIPS 204 PQ hybrid).
        #[arg(long, default_value = "ed25519")]
        alg: String,
        /// Encrypt private seed material at rest with Argon2id + ChaCha20-Poly1305 (#570).
        #[arg(long)]
        encrypt: bool,
    },
    /// Sign (or `--prepare` unsigned) a root human approval capability (`corvid-cap/v1` or `corvid-cap/v2`).
    Approve {
        /// Path to the human's key file (omit when using `--prepare`).
        #[arg(long)]
        key: Option<PathBuf>,
        /// Issuer Algorand address (required with `--prepare` when no `--key` is supplied).
        #[arg(long)]
        issuer: Option<String>,
        /// Emit an unsigned `corvid-cap/v2` token + canonical digest for external/hardware-wallet signing.
        #[arg(long)]
        prepare: bool,
        /// Emit `corvid-cap/v2` envelope even with a classical `corvid-key/v1` key.
        #[arg(long)]
        v2: bool,
        /// Algorand address of the orchestrator receiving this root capability.
        #[arg(long)]
        subject: String,
        /// Repository identifier, e.g. `CorvidLabs/wyvern`.
        #[arg(long)]
        repo: String,
        /// Quest or change identifier, e.g. `q-25`.
        #[arg(long)]
        quest: String,
        /// Allowed action (repeatable), e.g. `--action read --action write`.
        #[arg(long = "action", required = true)]
        actions: Vec<String>,
        /// Allowed path glob/prefix (repeatable), e.g. `--path "godot/**"`.
        #[arg(long = "path", required = true)]
        paths: Vec<String>,
        /// Exact human intent or approval text (hashed into `intent_digest`).
        #[arg(long)]
        intent: String,
        /// Lifetime in seconds (default 3600).
        #[arg(long, default_value_t = 3600)]
        ttl: u64,
        /// Whether the subject may delegate narrowed child capabilities.
        #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
        can_delegate: bool,
        /// Maximum delegation hops below the root (default 3).
        #[arg(long, default_value_t = 3)]
        max_depth: usize,
        /// Optional Unix timestamp override for deterministic tests.
        #[arg(long)]
        now: Option<u64>,
    },
    /// Attach and verify a detached signature (`ed25519` or `ml-dsa-65`) onto a prepared `corvid-cap/v2` token.
    AttachSig {
        /// Path to the prepared or partially signed `corvid-cap/v2` JSON token file.
        #[arg(long)]
        token: PathBuf,
        /// Signature algorithm: `ed25519`, `ed25519-mx` (Algorand MX-prefixed wallet signData), or `ml-dsa-65`.
        #[arg(long)]
        alg: String,
        /// Base64url-encoded signature bytes.
        #[arg(long, allow_hyphen_values = true)]
        sig: String,
        /// Base64url-encoded ML-DSA-65 verifying key (required when `--alg ml-dsa-65`).
        #[arg(long, allow_hyphen_values = true)]
        pubkey: Option<String>,
    },
    /// Narrow and delegate a child capability from a parent token to a downstream agent.
    Delegate {
        /// Path to the parent token JSON file (or a chain JSON array; the last token is used).
        #[arg(long)]
        parent: PathBuf,
        /// Path to the delegator's key file (`corvid-key/v1` or `corvid-key/v2`).
        #[arg(long)]
        key: PathBuf,
        /// Algorand address of the downstream agent receiving the narrowed capability.
        #[arg(long)]
        subject: String,
        /// Narrowed actions (repeatable; must be a subset of parent actions).
        #[arg(long = "action", required = true)]
        actions: Vec<String>,
        /// Narrowed paths (repeatable; must be covered by parent paths).
        #[arg(long = "path", required = true)]
        paths: Vec<String>,
        /// Lifetime in seconds (cannot exceed parent expiry).
        #[arg(long, default_value_t = 1800)]
        ttl: u64,
        /// Whether the downstream agent may delegate further (default false).
        #[arg(long, default_value_t = false, action = clap::ArgAction::Set)]
        can_delegate: bool,
        /// Short human-readable delegation note.
        #[arg(long, default_value = "")]
        note: String,
        /// Optional Unix timestamp override for deterministic tests.
        #[arg(long)]
        now: Option<u64>,
    },
    /// Verify a `corvid-cap/v1` or `corvid-cap/v2` capability chain offline against a trusted human address.
    VerifyChain {
        /// Path to the JSON array of capability tokens `[root, ..., leaf]`.
        #[arg(long)]
        chain: PathBuf,
        /// Trusted human root Algorand address.
        #[arg(long)]
        trusted_human: String,
        /// Verification policy: `classical` (default) or `hybrid` (requires Ed25519 + ML-DSA-65 on every hop).
        #[arg(long, default_value = "classical")]
        policy: String,
        /// Required repository match.
        #[arg(long)]
        repo: Option<String>,
        /// Required action authorization.
        #[arg(long)]
        action: Option<String>,
        /// Required path authorization.
        #[arg(long)]
        path: Option<String>,
        /// Revoked Algorand address (repeatable; also auto-loads `.chough/trust/revocations.json` if present).
        #[arg(long = "revoked")]
        revoked: Vec<String>,
        /// Optional Unix timestamp override for deterministic tests.
        #[arg(long)]
        now: Option<u64>,
    },
    /// Compute the deterministic Algorand MainNet anchor note (`corvid-attest/v1` or `corvid-attest/v2`).
    AnchorNote {
        /// Path to the JSON array of capability tokens `[root, ..., leaf]`.
        #[arg(long)]
        chain: PathBuf,
    },
    /// Sign a commit attestation with Ed25519 (or hybrid `ed25519+ml-dsa-65`) and store it in `refs/notes/attest`.
    Sign {
        /// Commit SHA or revision (default HEAD).
        #[arg(long, default_value = "HEAD")]
        commit: String,
        /// Path to the signer's key file (`corvid-key/v1` or `corvid-key/v2`).
        #[arg(long)]
        key: PathBuf,
        /// Reviewer identity, e.g. `human:0xLeif` or `agent:qwen4`.
        #[arg(long)]
        reviewer: String,
        /// Verdict: `proceed`, `review`, or `block`.
        #[arg(long, default_value = "proceed")]
        verdict: String,
        /// Confidence in `0.0..=1.0`.
        #[arg(long, default_value_t = 1.0)]
        confidence: f64,
        /// Record that tests passed.
        #[arg(long)]
        tests_passed: bool,
        /// Record that a human approved the change.
        #[arg(long)]
        human_approved: bool,
        /// Optional capability chain digest linking this commit to an approved chain.
        #[arg(long)]
        chain_digest: Option<String>,
        /// Optional note.
        #[arg(long, default_value = "")]
        note: String,
    },
    /// Verify commit attestations in `refs/notes/attest`; any tampered signature exits non-zero.
    Verify {
        /// Commit SHA or revision (default HEAD).
        #[arg(long, default_value = "HEAD")]
        commit: String,
        /// Require at least one valid signature from this Algorand address.
        #[arg(long)]
        trusted_signer: Option<String>,
        /// Verification policy: `classical` (default) or `hybrid` (requires Ed25519 + ML-DSA-65).
        #[arg(long, default_value = "classical")]
        policy: String,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct KeyEncryption {
    kdf: String,
    cipher: String,
    salt_b64: String,
    nonce_b64: String,
    ciphertext_b64: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct EncryptedSeedPayload {
    seed_hex: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pq_seed_hex: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct KeyFile {
    version: String,
    label: String,
    address: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    seed_hex: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    alg: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pq_alg: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pq_pubkey_b64: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pq_seed_hex: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    key_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    encryption: Option<KeyEncryption>,
}

struct LoadedKey {
    ed_signing: SigningKey,
    address: String,
    pq_signing: Option<MlDsaSigningKey<MlDsa65>>,
    pq_pubkey_b64: Option<String>,
    key_id: Option<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct CapSig {
    alg: String,
    kid: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pubkey: Option<String>,
    sig: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct CapToken {
    payload: Value,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    sig: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    signatures: Option<Vec<CapSig>>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct CommitAttestationRecord {
    commit: String,
    reviewer: String,
    verdict: String,
    confidence: f64,
    tests_passed: bool,
    human_approved: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    chain_digest: Option<String>,
    note: String,
    timestamp: u64,
    public_key: String,
    signature: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pq_alg: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pq_public_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pq_signature: Option<String>,
}

#[derive(Clone, Debug, Deserialize)]
struct RevocationFile {
    #[serde(default)]
    revoked: Vec<String>,
}

pub(super) fn run(root: &Path, command: AttestCommand) -> Result<()> {
    match command {
        AttestCommand::Keygen {
            key,
            label,
            alg,
            encrypt,
        } => cmd_keygen(&key, &label, &alg, encrypt),
        AttestCommand::Approve {
            key,
            issuer,
            prepare,
            v2,
            subject,
            repo,
            quest,
            actions,
            paths,
            intent,
            ttl,
            can_delegate,
            max_depth,
            now,
        } => cmd_approve(
            key.as_deref(),
            issuer.as_deref(),
            prepare,
            v2,
            &subject,
            &repo,
            &quest,
            actions,
            paths,
            &intent,
            ttl,
            can_delegate,
            max_depth,
            now.unwrap_or_else(unix_now),
        ),
        AttestCommand::AttachSig {
            token,
            alg,
            sig,
            pubkey,
        } => cmd_attach_sig(&token, &alg, &sig, pubkey.as_deref()),
        AttestCommand::Delegate {
            parent,
            key,
            subject,
            actions,
            paths,
            ttl,
            can_delegate,
            note,
            now,
        } => cmd_delegate(
            &parent,
            &key,
            &subject,
            actions,
            paths,
            ttl,
            can_delegate,
            &note,
            now.unwrap_or_else(unix_now),
        ),
        AttestCommand::VerifyChain {
            chain,
            trusted_human,
            policy,
            repo,
            action,
            path,
            revoked,
            now,
        } => cmd_verify_chain(
            root,
            &chain,
            &trusted_human,
            &policy,
            repo.as_deref(),
            action.as_deref(),
            path.as_deref(),
            &revoked,
            now.unwrap_or_else(unix_now),
        ),
        AttestCommand::AnchorNote { chain } => cmd_anchor_note(&chain),
        AttestCommand::Sign {
            commit,
            key,
            reviewer,
            verdict,
            confidence,
            tests_passed,
            human_approved,
            chain_digest,
            note,
        } => cmd_sign(
            root,
            &commit,
            &key,
            &reviewer,
            &verdict,
            confidence,
            tests_passed,
            human_approved,
            chain_digest,
            &note,
        ),
        AttestCommand::Verify {
            commit,
            trusted_signer,
            policy,
        } => cmd_verify(root, &commit, trusted_signer.as_deref(), &policy),
    }
}

// MARK: - Algorand Ed25519 address codec & Hybrid Key ID

fn base32_encode(bytes: &[u8]) -> String {
    let mut bits: u32 = 0;
    let mut value: u32 = 0;
    let mut out = String::with_capacity((bytes.len() * 8).div_ceil(5));
    for &byte in bytes {
        value = (value << 8) | u32::from(byte);
        bits += 8;
        while bits >= 5 {
            out.push(BASE32_ALPHABET[((value >> (bits - 5)) & 31) as usize] as char);
            bits -= 5;
        }
    }
    if bits > 0 {
        out.push(BASE32_ALPHABET[((value << (5 - bits)) & 31) as usize] as char);
    }
    out
}

fn base32_decode(input: &str) -> Result<Vec<u8>> {
    let mut bits: u32 = 0;
    let mut value: u32 = 0;
    let mut out = Vec::with_capacity(input.len() * 5 / 8);
    for ch in input.bytes() {
        let upper = ch.to_ascii_uppercase();
        let idx = match upper {
            b'A'..=b'Z' => upper - b'A',
            b'2'..=b'7' => upper - b'2' + 26,
            _ => bail!("invalid base32 character in Algorand address"),
        };
        value = (value << 5) | u32::from(idx);
        bits += 5;
        if bits >= 8 {
            out.push(((value >> (bits - 8)) & 0xff) as u8);
            bits -= 8;
        }
    }
    Ok(out)
}

pub(super) fn pubkey_to_algorand_address(pubkey: &[u8; 32]) -> String {
    let hash = Sha512_256::digest(pubkey);
    let mut raw = [0u8; 36];
    raw[..32].copy_from_slice(pubkey);
    raw[32..36].copy_from_slice(&hash[28..32]);
    base32_encode(&raw)
}

pub(super) fn algorand_address_to_pubkey(address: &str) -> Result<[u8; 32]> {
    if address.len() != 58 {
        bail!(
            "invalid Algorand address length: expected 58 characters, got {}",
            address.len()
        );
    }
    let decoded = base32_decode(address)?;
    if decoded.len() != 36 {
        bail!("invalid Algorand address payload length");
    }
    let mut pubkey = [0u8; 32];
    pubkey.copy_from_slice(&decoded[..32]);
    let expected = Sha512_256::digest(pubkey);
    if decoded[32..36] != expected[28..32] {
        bail!("Algorand address checksum mismatch");
    }
    if pubkey_to_algorand_address(&pubkey) != address {
        bail!("non-canonical Algorand address encoding");
    }
    Ok(pubkey)
}

fn hybrid_key_id(ed_pubkey: &[u8; 32], pq_pubkey: &[u8]) -> String {
    let mut hasher = Sha512_256::new();
    hasher.update(ed_pubkey);
    hasher.update(pq_pubkey);
    let digest = hasher.finalize();
    format!("hybrid:ed25519-mldsa65:{}", base32_encode(&digest))
}

fn mldsa_kid(pq_pubkey: &[u8]) -> String {
    let digest = Sha512_256::digest(pq_pubkey);
    format!("mldsa65:{}", base32_encode(&digest[..16]))
}

// MARK: - Base64url + Hex + Canonical JSON

fn base64url_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity((bytes.len() * 4).div_ceil(3));
    let mut i = 0;
    while i + 3 <= bytes.len() {
        let n =
            (u32::from(bytes[i]) << 16) | (u32::from(bytes[i + 1]) << 8) | u32::from(bytes[i + 2]);
        out.push(BASE64URL_ALPHABET[((n >> 18) & 63) as usize] as char);
        out.push(BASE64URL_ALPHABET[((n >> 12) & 63) as usize] as char);
        out.push(BASE64URL_ALPHABET[((n >> 6) & 63) as usize] as char);
        out.push(BASE64URL_ALPHABET[(n & 63) as usize] as char);
        i += 3;
    }
    let rem = bytes.len() - i;
    if rem == 1 {
        let n = u32::from(bytes[i]) << 16;
        out.push(BASE64URL_ALPHABET[((n >> 18) & 63) as usize] as char);
        out.push(BASE64URL_ALPHABET[((n >> 12) & 63) as usize] as char);
    } else if rem == 2 {
        let n = (u32::from(bytes[i]) << 16) | (u32::from(bytes[i + 1]) << 8);
        out.push(BASE64URL_ALPHABET[((n >> 18) & 63) as usize] as char);
        out.push(BASE64URL_ALPHABET[((n >> 12) & 63) as usize] as char);
        out.push(BASE64URL_ALPHABET[((n >> 6) & 63) as usize] as char);
    }
    out
}

fn base64url_decode(input: &str) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf: u32 = 0;
    let mut bits: u32 = 0;
    for ch in input.bytes() {
        if ch == b'=' {
            continue;
        }
        let val = match ch {
            b'A'..=b'Z' => ch - b'A',
            b'a'..=b'z' => ch - b'a' + 26,
            b'0'..=b'9' => ch - b'0' + 52,
            b'-' => 62,
            b'_' => 63,
            _ => bail!("invalid base64url character"),
        };
        buf = (buf << 6) | u32::from(val);
        bits += 6;
        if bits >= 8 {
            out.push(((buf >> (bits - 8)) & 0xff) as u8);
            bits -= 8;
        }
    }
    Ok(out)
}

fn hex_encode(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn hex_decode(input: &str) -> Result<Vec<u8>> {
    if !input.len().is_multiple_of(2) {
        bail!("hex string has odd length");
    }
    let mut out = Vec::with_capacity(input.len() / 2);
    let bytes = input.as_bytes();
    for i in (0..bytes.len()).step_by(2) {
        let hi = (bytes[i] as char)
            .to_digit(16)
            .ok_or_else(|| anyhow!("invalid hex character"))?;
        let lo = (bytes[i + 1] as char)
            .to_digit(16)
            .ok_or_else(|| anyhow!("invalid hex character"))?;
        out.push(((hi << 4) | lo) as u8);
    }
    Ok(out)
}

fn canonical_json(value: &Value) -> String {
    match value {
        Value::Null => "null".to_string(),
        Value::Bool(b) => if *b { "true" } else { "false" }.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => serde_json::to_string(s).unwrap_or_else(|_| "\"\"".to_string()),
        Value::Array(items) => {
            let inner: Vec<String> = items.iter().map(canonical_json).collect();
            format!("[{}]", inner.join(","))
        }
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            let inner: Vec<String> = keys
                .into_iter()
                .map(|k| {
                    let ks = serde_json::to_string(k).unwrap_or_else(|_| "\"\"".to_string());
                    format!("{ks}:{}", canonical_json(&map[k]))
                })
                .collect();
            format!("{{{}}}", inner.join(","))
        }
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    hex_encode(&Sha256::digest(bytes))
}

fn random_uuid_v4() -> Result<String> {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).map_err(|e| anyhow!("failed to read OS randomness: {e}"))?;
    b[6] = (b[6] & 0x0f) | 0x40;
    b[8] = (b[8] & 0x3f) | 0x80;
    Ok(format!(
        "{}-{}-{}-{}-{}",
        hex_encode(&b[0..4]),
        hex_encode(&b[4..6]),
        hex_encode(&b[6..8]),
        hex_encode(&b[8..10]),
        hex_encode(&b[10..16])
    ))
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

// MARK: - ML-DSA-65 helpers

fn mldsa_verify_bytes(pubkey_b64: &str, sig_b64: &str, msg: &[u8], ctx: &[u8]) -> Result<bool> {
    let pk_bytes = base64url_decode(pubkey_b64)?;
    let sig_bytes = base64url_decode(sig_b64)?;
    let pk_enc: MlDsaEncodedVk<MlDsa65> = pk_bytes
        .as_slice()
        .try_into()
        .map_err(|_| anyhow!("invalid ML-DSA-65 verifying key length"))?;
    let sig_enc: MlDsaEncodedSig<MlDsa65> = sig_bytes
        .as_slice()
        .try_into()
        .map_err(|_| anyhow!("invalid ML-DSA-65 signature length"))?;
    let vk = MlDsaVerifyingKey::<MlDsa65>::decode(&pk_enc);
    let Some(sig) = MlDsaSignature::<MlDsa65>::decode(&sig_enc) else {
        return Ok(false);
    };
    Ok(vk.verify_with_context(msg, ctx, &sig))
}

// MARK: - Key management & encrypted key storage (#570)

fn read_passphrase(prompt: &str) -> Result<String> {
    if let Ok(val) = std::env::var("CHOUGH_KEY_PASSPHRASE")
        && !val.is_empty()
    {
        return Ok(val);
    }
    #[cfg(unix)]
    {
        use std::io::{BufRead, Write};
        use std::os::unix::io::AsRawFd;
        let Ok(tty) = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open("/dev/tty")
        else {
            bail!(
                "refused:key-locked: key file is passphrase-encrypted and no interactive terminal or CHOUGH_KEY_PASSPHRASE is available; an agent cannot unlock a human-encrypted key."
            );
        };
        let fd = tty.as_raw_fd();
        let mut orig = std::mem::MaybeUninit::<libc::termios>::uninit();
        let had_termios = unsafe { libc::tcgetattr(fd, orig.as_mut_ptr()) == 0 };
        if had_termios {
            let mut no_echo = unsafe { orig.assume_init() };
            no_echo.c_lflag &= !libc::ECHO;
            unsafe {
                libc::tcsetattr(fd, libc::TCSANOW, &no_echo);
            }
        }
        let _ = write!(std::io::stderr(), "{prompt}");
        let _ = std::io::stderr().flush();
        let mut line = String::new();
        let read_res = std::io::BufReader::new(&tty).read_line(&mut line);
        if had_termios {
            let orig = unsafe { orig.assume_init() };
            unsafe {
                libc::tcsetattr(fd, libc::TCSANOW, &orig);
            }
        }
        let _ = writeln!(std::io::stderr());
        read_res.with_context(|| "failed to read passphrase from /dev/tty")?;
        let trimmed = line.trim_end_matches(&['\r', '\n'][..]).to_string();
        if trimmed.is_empty() {
            bail!("refused:key-locked: empty passphrase");
        }
        Ok(trimmed)
    }
    #[cfg(not(unix))]
    {
        let _ = prompt;
        bail!(
            "refused:key-locked: key file is passphrase-encrypted; set CHOUGH_KEY_PASSPHRASE to unlock."
        );
    }
}

fn derive_kdf_key(passphrase: &str, salt: &[u8]) -> Result<[u8; 32]> {
    let mut kdf_key = [0u8; 32];
    getrandom::fill(&mut kdf_key).map_err(|e| anyhow!("failed to read OS randomness: {e}"))?;
    Argon2::default()
        .hash_password_into(passphrase.as_bytes(), salt, &mut kdf_key)
        .map_err(|e| anyhow!("Argon2id key derivation failed: {e}"))?;
    Ok(kdf_key)
}

fn encrypt_seeds(
    address: &str,
    passphrase: &str,
    seed_hex: &str,
    pq_seed_hex: Option<&str>,
) -> Result<KeyEncryption> {
    if passphrase.is_empty() {
        bail!("refused:key-locked: passphrase must not be empty");
    }
    let mut salt = [0u8; 16];
    getrandom::fill(&mut salt).map_err(|e| anyhow!("failed to read OS randomness: {e}"))?;
    let mut nonce_bytes = [0u8; 12];
    getrandom::fill(&mut nonce_bytes).map_err(|e| anyhow!("failed to read OS randomness: {e}"))?;
    let kdf_key = derive_kdf_key(passphrase, &salt)?;
    let cipher = ChaCha20Poly1305::new_from_slice(&kdf_key)
        .map_err(|e| anyhow!("cipher init failed: {e}"))?;
    let plaintext = serde_json::to_vec(&EncryptedSeedPayload {
        seed_hex: seed_hex.to_string(),
        pq_seed_hex: pq_seed_hex.map(str::to_string),
    })?;
    let aad = format!("corvid-key-enc/v1:{address}");
    let ciphertext = cipher
        .encrypt(
            Nonce::from_slice(&nonce_bytes),
            Payload {
                msg: &plaintext,
                aad: aad.as_bytes(),
            },
        )
        .map_err(|_| anyhow!("key encryption failed"))?;
    Ok(KeyEncryption {
        kdf: "argon2id".to_string(),
        cipher: "chacha20-poly1305".to_string(),
        salt_b64: base64url_encode(&salt),
        nonce_b64: base64url_encode(&nonce_bytes),
        ciphertext_b64: base64url_encode(&ciphertext),
    })
}

fn decrypt_seeds(address: &str, enc: &KeyEncryption) -> Result<EncryptedSeedPayload> {
    if enc.kdf != "argon2id" || enc.cipher != "chacha20-poly1305" {
        bail!(
            "unsupported key encryption suite: kdf={} cipher={}",
            enc.kdf,
            enc.cipher
        );
    }
    let passphrase = read_passphrase("Passphrase for encrypted Chough key: ")?;
    let salt = base64url_decode(&enc.salt_b64)?;
    let nonce_bytes = base64url_decode(&enc.nonce_b64)?;
    if nonce_bytes.len() != 12 {
        bail!("invalid encrypted key nonce length");
    }
    let ciphertext = base64url_decode(&enc.ciphertext_b64)?;
    let kdf_key = derive_kdf_key(&passphrase, &salt)?;
    let cipher = ChaCha20Poly1305::new_from_slice(&kdf_key)
        .map_err(|e| anyhow!("cipher init failed: {e}"))?;
    let aad = format!("corvid-key-enc/v1:{address}");
    let plaintext = cipher
        .decrypt(
            Nonce::from_slice(&nonce_bytes),
            Payload {
                msg: &ciphertext,
                aad: aad.as_bytes(),
            },
        )
        .map_err(|_| {
            anyhow!("refused:key-decrypt-failed: wrong passphrase or tampered encrypted key file")
        })?;
    serde_json::from_slice(&plaintext).with_context(|| "invalid decrypted key seed payload")
}

fn load_key(path: &Path) -> Result<LoadedKey> {
    let text = std::fs::read_to_string(path).with_context(|| "could not read signing key file")?;
    let kf: KeyFile =
        serde_json::from_str(&text).with_context(|| "invalid signing key file JSON")?;

    let (seed_hex, pq_seed_hex) = if let Some(enc) = &kf.encryption {
        if kf.seed_hex.is_some() || kf.pq_seed_hex.is_some() {
            bail!(
                "refused:key-malformed: encrypted key file must not also carry plaintext seed_hex or pq_seed_hex"
            );
        }
        let decrypted = decrypt_seeds(&kf.address, enc)?;
        (decrypted.seed_hex, decrypted.pq_seed_hex)
    } else {
        let seed_hex = kf
            .seed_hex
            .clone()
            .ok_or_else(|| anyhow!("signing key file missing seed_hex and encryption"))?;
        (seed_hex, kf.pq_seed_hex.clone())
    };
    if (kf.alg.as_deref() == Some("ed25519+ml-dsa-65") || kf.version == "corvid-key/v2")
        && pq_seed_hex.is_none()
    {
        bail!(
            "refused:key-downgrade: hybrid key file declares ed25519+ml-dsa-65/corvid-key/v2 but lacks pq_seed_hex"
        );
    }

    let seed_vec = hex_decode(&seed_hex)?;
    if seed_vec.len() != 32 {
        bail!("invalid signing key seed length");
    }
    let mut seed = [0u8; 32];
    seed.copy_from_slice(&seed_vec);
    let ed_signing = SigningKey::from_bytes(&seed);
    let derived = pubkey_to_algorand_address(ed_signing.verifying_key().as_bytes());
    if derived != kf.address {
        bail!("signing key file address does not match Ed25519 public key");
    }

    let (pq_signing, pq_pubkey_b64, key_id) = if let Some(pq_seed_hex) = &pq_seed_hex {
        let pq_vec = hex_decode(pq_seed_hex)?;
        if pq_vec.len() != 32 {
            bail!("invalid ML-DSA-65 seed length");
        }
        let mut pq_arr = [0u8; 32];
        pq_arr.copy_from_slice(&pq_vec);
        let pq_seed: MlDsaSeed = pq_arr.into();
        let pq_sk = MlDsaSigningKey::<MlDsa65>::from_seed(&pq_seed);
        let pq_vk_enc = pq_sk.verifying_key().encode();
        let derived_pq_b64 = base64url_encode(pq_vk_enc.as_slice());
        if let Some(expected) = &kf.pq_pubkey_b64
            && expected != &derived_pq_b64
        {
            bail!("signing key file pq_pubkey_b64 does not match ML-DSA-65 key");
        }
        let derived_kid =
            hybrid_key_id(ed_signing.verifying_key().as_bytes(), pq_vk_enc.as_slice());
        if let Some(expected_kid) = &kf.key_id
            && expected_kid != &derived_kid
        {
            bail!("signing key file key_id does not match hybrid public keys");
        }
        (Some(pq_sk), Some(derived_pq_b64), Some(derived_kid))
    } else {
        (None, None, None)
    };

    Ok(LoadedKey {
        ed_signing,
        address: derived,
        pq_signing,
        pq_pubkey_b64,
        key_id,
    })
}

fn reject_unshowable(field: &str, value: &str) -> Result<()> {
    if let Some(held) = crate::leaks::unshowable(value) {
        bail!("refused:leak: {field} holds {held}; nothing was written");
    }
    Ok(())
}

/// The Git worktree `path` would sit in, when there is one: its nearest existing
/// directory asked with `git rev-parse --show-toplevel`.
fn worktree_holding(path: &Path) -> Option<String> {
    let absolute = std::path::absolute(path).ok()?;
    let mut dir = absolute.parent()?.to_path_buf();
    while !dir.is_dir() {
        dir = dir.parent()?.to_path_buf();
    }
    let output = std::process::Command::new("git")
        .arg("-C")
        .arg(&dir)
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Where a key file may not go: over an existing file, or anywhere inside a Git
/// worktree, where one `git add` would commit the seed that signs as its owner.
fn refuse_key_path(key_path: &Path) -> Result<()> {
    if std::fs::symlink_metadata(key_path).is_ok() {
        bail!(
            "refused:key-exists: --key names a file that already exists, and a key file is never overwritten, since that would lose the key it holds; nothing was written.\nChoose a new path, or move the old file away first if you mean to replace it."
        );
    }
    if worktree_holding(key_path).is_some() {
        bail!(
            "refused:key-in-repository: --key names a path inside a Git worktree, where one `git add` would commit the private key; nothing was written.\nKeep keys outside every repository, for example under ~/.config/chough/keys/."
        );
    }
    Ok(())
}

fn write_secret_file(path: &Path, serialized: &str) -> Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    #[cfg(unix)]
    {
        use std::io::Write as _;
        use std::os::unix::fs::OpenOptionsExt;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path)?;
        file.write_all(serialized.as_bytes())?;
    }
    #[cfg(not(unix))]
    {
        use std::io::Write as _;
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path)?
            .write_all(serialized.as_bytes())?;
    }
    Ok(())
}

fn cmd_keygen(key_path: &Path, label: &str, alg: &str, encrypt: bool) -> Result<()> {
    reject_unshowable("--label", label)?;
    refuse_key_path(key_path)?;
    if !matches!(alg, "ed25519" | "ed25519+ml-dsa-65") {
        bail!("invalid --alg: expected `ed25519` or `ed25519+ml-dsa-65`");
    }
    let passphrase = if encrypt {
        Some(read_passphrase(
            "New passphrase for encrypted Chough key: ",
        )?)
    } else {
        None
    };
    let mut seed = [0u8; 32];
    getrandom::fill(&mut seed).map_err(|e| anyhow!("failed to read OS randomness: {e}"))?;
    let signing_key = SigningKey::from_bytes(&seed);
    let address = pubkey_to_algorand_address(signing_key.verifying_key().as_bytes());
    let seed_hex = hex_encode(&seed);

    if alg == "ed25519" {
        let (plain_seed, encryption) = if let Some(pass) = passphrase.as_deref() {
            (None, Some(encrypt_seeds(&address, pass, &seed_hex, None)?))
        } else {
            (Some(seed_hex), None)
        };
        let key_file = KeyFile {
            version: "corvid-key/v1".to_string(),
            label: label.to_string(),
            address: address.clone(),
            seed_hex: plain_seed,
            alg: None,
            pq_alg: None,
            pq_pubkey_b64: None,
            pq_seed_hex: None,
            key_id: None,
            encryption,
        };
        let mut serialized = serde_json::to_string_pretty(&key_file)?;
        serialized.push('\n');
        write_secret_file(key_path, &serialized)?;
        return crate::records::print_json(&json!({
            "version": key_file.version,
            "label": label,
            "address": address,
            "encrypted": encrypt
        }));
    }

    let mut pq_seed_bytes = [0u8; 32];
    getrandom::fill(&mut pq_seed_bytes)
        .map_err(|e| anyhow!("failed to read OS randomness: {e}"))?;
    let pq_seed: MlDsaSeed = pq_seed_bytes.into();
    let pq_sk = MlDsaSigningKey::<MlDsa65>::from_seed(&pq_seed);
    let pq_vk_enc = pq_sk.verifying_key().encode();
    let pq_pubkey_b64 = base64url_encode(pq_vk_enc.as_slice());
    let key_id = hybrid_key_id(signing_key.verifying_key().as_bytes(), pq_vk_enc.as_slice());
    let pq_seed_hex = hex_encode(&pq_seed_bytes);

    let (plain_seed, plain_pq_seed, encryption) = if let Some(pass) = passphrase.as_deref() {
        (
            None,
            None,
            Some(encrypt_seeds(
                &address,
                pass,
                &seed_hex,
                Some(&pq_seed_hex),
            )?),
        )
    } else {
        (Some(seed_hex), Some(pq_seed_hex), None)
    };

    let key_file = KeyFile {
        version: "corvid-key/v2".to_string(),
        label: label.to_string(),
        address: address.clone(),
        seed_hex: plain_seed,
        alg: Some("ed25519+ml-dsa-65".to_string()),
        pq_alg: Some("ml-dsa-65".to_string()),
        pq_pubkey_b64: Some(pq_pubkey_b64.clone()),
        pq_seed_hex: plain_pq_seed,
        key_id: Some(key_id.clone()),
        encryption,
    };
    let mut serialized = serde_json::to_string_pretty(&key_file)?;
    serialized.push('\n');
    write_secret_file(key_path, &serialized)?;
    crate::records::print_json(&json!({
        "version": "corvid-key/v2",
        "alg": "ed25519+ml-dsa-65",
        "label": label,
        "address": address,
        "pq_alg": "ml-dsa-65",
        "pq_pubkey_b64": pq_pubkey_b64,
        "key_id": key_id,
        "encrypted": encrypt
    }))
}

// MARK: - Capability tokens & chain verification (`corvid-cap/v1` and `corvid-cap/v2`)

fn cap_v2_signable_bytes(payload: &Value) -> Vec<u8> {
    let canonical = canonical_json(payload);
    let mut bytes = Vec::with_capacity(PQ_DOMAIN_CAP_V2.len() + 1 + canonical.len());
    bytes.extend_from_slice(PQ_DOMAIN_CAP_V2);
    bytes.push(0);
    bytes.extend_from_slice(canonical.as_bytes());
    bytes
}

fn sign_token_v1(payload: Value, loaded: &LoadedKey) -> CapToken {
    let canonical = canonical_json(&payload);
    let sig: Signature = loaded.ed_signing.sign(canonical.as_bytes());
    CapToken {
        payload,
        sig: Some(base64url_encode(&sig.to_bytes())),
        signatures: None,
    }
}

fn sign_token_v2(payload: Value, loaded: &LoadedKey) -> Result<CapToken> {
    let msg = cap_v2_signable_bytes(&payload);
    let ed_sig: Signature = loaded.ed_signing.sign(&msg);
    let mut sigs = vec![CapSig {
        alg: "ed25519".to_string(),
        kid: format!("algo:{}", loaded.address),
        pubkey: None,
        sig: base64url_encode(&ed_sig.to_bytes()),
    }];
    if let (Some(pq_sk), Some(pq_pk_b64)) = (&loaded.pq_signing, &loaded.pq_pubkey_b64) {
        let pq_sig = pq_sk
            .expanded_key()
            .sign_deterministic(&msg, PQ_DOMAIN_CAP_V2)
            .map_err(|e| anyhow!("ML-DSA-65 signing failed: {e}"))?;
        let pq_vk_bytes = pq_sk.verifying_key().encode();
        sigs.push(CapSig {
            alg: "ml-dsa-65".to_string(),
            kid: mldsa_kid(pq_vk_bytes.as_slice()),
            pubkey: Some(pq_pk_b64.clone()),
            sig: base64url_encode(pq_sig.encode().as_slice()),
        });
    }
    Ok(CapToken {
        payload,
        sig: None,
        signatures: Some(sigs),
    })
}

fn verify_ed25519_sig(issuer: &str, msg: &[u8], sig_b64: &str) -> Result<bool> {
    let pubkey_bytes = algorand_address_to_pubkey(issuer)?;
    let verifying_key = VerifyingKey::from_bytes(&pubkey_bytes)
        .map_err(|e| anyhow!("invalid Ed25519 verifying key: {e}"))?;
    let sig_bytes = base64url_decode(sig_b64)?;
    if sig_bytes.len() != 64 {
        return Ok(false);
    }
    let mut arr = [0u8; 64];
    arr.copy_from_slice(&sig_bytes);
    let sig = Signature::from_bytes(&arr);
    Ok(verifying_key.verify(msg, &sig).is_ok())
}

/// Returns `(has_valid_ed25519, has_valid_pq)` when all present signatures verify,
/// or `Err(...)` if any signature fails or is malformed.
fn verify_token_signatures(token: &CapToken) -> Result<(bool, bool)> {
    let version = token
        .payload
        .get("version")
        .and_then(Value::as_str)
        .unwrap_or("");
    let issuer = token
        .payload
        .get("issuer")
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("missing issuer"))?;

    if version == "corvid-cap/v1" {
        let sig_b64 = token
            .sig
            .as_deref()
            .ok_or_else(|| anyhow!("missing v1 signature"))?;
        let canonical = canonical_json(&token.payload);
        if !verify_ed25519_sig(issuer, canonical.as_bytes(), sig_b64)? {
            bail!("Ed25519 signature verification failed (tampered)");
        }
        return Ok((true, false));
    }

    if version == "corvid-cap/v2" {
        let sigs = token
            .signatures
            .as_ref()
            .ok_or_else(|| anyhow!("missing v2 signatures array"))?;
        if sigs.is_empty() {
            bail!("unsigned corvid-cap/v2 token (signatures array is empty)");
        }
        let msg = cap_v2_signable_bytes(&token.payload);
        let mut has_ed = false;
        let mut has_pq = false;
        for entry in sigs {
            match entry.alg.as_str() {
                "ed25519" => {
                    if !verify_ed25519_sig(issuer, &msg, &entry.sig)? {
                        bail!("Ed25519 signature verification failed (tampered)");
                    }
                    has_ed = true;
                }
                "ed25519-mx" => {
                    let mut mx_msg = Vec::with_capacity(2 + msg.len());
                    mx_msg.extend_from_slice(b"MX");
                    mx_msg.extend_from_slice(&msg);
                    if !verify_ed25519_sig(issuer, &mx_msg, &entry.sig)? {
                        bail!("Ed25519-MX signature verification failed (tampered)");
                    }
                    has_ed = true;
                }
                "ml-dsa-65" => {
                    let pk_b64 = entry
                        .pubkey
                        .as_deref()
                        .ok_or_else(|| anyhow!("ml-dsa-65 signature missing pubkey"))?;
                    let ed_pk = algorand_address_to_pubkey(issuer)?;
                    let pq_pk_bytes = base64url_decode(pk_b64)?;
                    let expected_kid = hybrid_key_id(&ed_pk, &pq_pk_bytes);
                    let payload_kid = token
                        .payload
                        .get("issuer_key_id")
                        .and_then(Value::as_str)
                        .ok_or_else(|| {
                            anyhow!("ml-dsa-65 signature requires signed issuer_key_id in payload")
                        })?;
                    if payload_kid != expected_kid {
                        bail!("ml-dsa-65 pubkey does not match signed issuer_key_id");
                    }
                    let expected_sig_kid = mldsa_kid(&pq_pk_bytes);
                    if entry.kid != expected_sig_kid {
                        bail!("ml-dsa-65 signature kid does not match pubkey");
                    }
                    if !mldsa_verify_bytes(pk_b64, &entry.sig, &msg, PQ_DOMAIN_CAP_V2)? {
                        bail!("ML-DSA-65 signature verification failed (tampered)");
                    }
                    has_pq = true;
                }
                other => bail!("unsupported signature algorithm '{other}'"),
            }
        }
        return Ok((has_ed, has_pq));
    }

    bail!("unsupported version {version}")
}

fn token_digest(token: &CapToken) -> Result<String> {
    let val = serde_json::to_value(token)?;
    Ok(sha256_hex(canonical_json(&val).as_bytes()))
}

fn is_safe_rel_path(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && !path.contains('\0')
        && path.split('/').all(|seg| seg != "..")
}

fn path_covers(allowed_pattern: &str, requested_path: &str) -> bool {
    if !is_safe_rel_path(allowed_pattern) || !is_safe_rel_path(requested_path) {
        return false;
    }
    if allowed_pattern == "**" || allowed_pattern == requested_path {
        return true;
    }
    if let Some(prefix) = allowed_pattern.strip_suffix("**")
        && prefix.ends_with('/')
    {
        return requested_path.starts_with(prefix);
    }
    false
}

#[allow(clippy::too_many_arguments)]
fn cmd_approve(
    key_path: Option<&Path>,
    issuer_arg: Option<&str>,
    prepare: bool,
    force_v2: bool,
    subject: &str,
    repo: &str,
    quest: &str,
    mut actions: Vec<String>,
    mut paths: Vec<String>,
    intent: &str,
    ttl: u64,
    can_delegate: bool,
    max_depth: usize,
    now: u64,
) -> Result<()> {
    let _ = algorand_address_to_pubkey(subject)
        .with_context(|| "invalid --subject Algorand address")?;
    reject_unshowable("--repo", repo)?;
    reject_unshowable("--quest", quest)?;
    for a in &actions {
        reject_unshowable("--action", a)?;
    }
    for p in &paths {
        reject_unshowable("--path", p)?;
    }
    actions.sort();
    actions.dedup();
    paths.sort();
    paths.dedup();

    if prepare {
        let issuer = issuer_arg.ok_or_else(|| {
            anyhow!(
                "--prepare requires --issuer <58-char Algorand address> (no private key needed)"
            )
        })?;
        let _ = algorand_address_to_pubkey(issuer)
            .with_context(|| "invalid --issuer Algorand address")?;
        let payload = json!({
            "version": "corvid-cap/v2",
            "kind": "root",
            "id": random_uuid_v4()?,
            "issuer": issuer,
            "subject": subject,
            "scope": {
                "repo": repo,
                "quest": quest,
                "actions": actions,
                "paths": paths
            },
            "intent_digest": sha256_hex(intent.as_bytes()),
            "issued_at": now,
            "expires_at": now.saturating_add(ttl),
            "can_delegate": can_delegate,
            "max_depth": max_depth
        });
        let signable = cap_v2_signable_bytes(&payload);
        let token = CapToken {
            payload,
            sig: None,
            signatures: Some(Vec::new()),
        };
        return crate::records::print_json(&json!({
            "token": token,
            "signable_sha256": sha256_hex(&signable),
            "signable_b64": base64url_encode(&signable)
        }));
    }

    let key_path = key_path.ok_or_else(|| {
        anyhow!("missing --key <path> (or pass --prepare --issuer <addr> for detached signing)")
    })?;
    let loaded = load_key(key_path)?;
    let use_v2 = force_v2 || loaded.pq_signing.is_some();
    let version = if use_v2 {
        "corvid-cap/v2"
    } else {
        "corvid-cap/v1"
    };
    let mut payload = json!({
        "version": version,
        "kind": "root",
        "id": random_uuid_v4()?,
        "issuer": loaded.address,
        "subject": subject,
        "scope": {
            "repo": repo,
            "quest": quest,
            "actions": actions,
            "paths": paths
        },
        "intent_digest": sha256_hex(intent.as_bytes()),
        "issued_at": now,
        "expires_at": now.saturating_add(ttl),
        "can_delegate": can_delegate,
        "max_depth": max_depth
    });
    if let Some(kid) = &loaded.key_id
        && let Some(obj) = payload.as_object_mut()
    {
        obj.insert("issuer_key_id".to_string(), json!(kid));
    }
    let token = if use_v2 {
        sign_token_v2(payload, &loaded)?
    } else {
        sign_token_v1(payload, &loaded)
    };
    crate::records::print_json(&serde_json::to_value(&token)?)
}

fn cmd_attach_sig(
    token_path: &Path,
    alg: &str,
    sig_b64: &str,
    pubkey_b64: Option<&str>,
) -> Result<()> {
    if !matches!(alg, "ed25519" | "ed25519-mx" | "ml-dsa-65") {
        bail!("invalid --alg: expected `ed25519`, `ed25519-mx`, or `ml-dsa-65`");
    }
    let text =
        std::fs::read_to_string(token_path).with_context(|| "could not read --token file")?;
    let val: Value = serde_json::from_str(&text)?;
    let mut token: CapToken = if let Some(inner) = val.get("token") {
        serde_json::from_value(inner.clone())?
    } else {
        serde_json::from_value(val)?
    };
    if token.payload.get("version").and_then(Value::as_str) != Some("corvid-cap/v2") {
        bail!("attach-sig only supports corvid-cap/v2 tokens");
    }
    let issuer = token
        .payload
        .get("issuer")
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("token missing issuer"))?;
    let msg = cap_v2_signable_bytes(&token.payload);

    let entry = match alg {
        "ed25519" => {
            if !verify_ed25519_sig(issuer, &msg, sig_b64)? {
                bail!("refused:attest-sig-invalid: detached Ed25519 signature does not verify");
            }
            CapSig {
                alg: "ed25519".to_string(),
                kid: format!("algo:{issuer}"),
                pubkey: None,
                sig: sig_b64.to_string(),
            }
        }
        "ed25519-mx" => {
            let mut mx_msg = Vec::with_capacity(2 + msg.len());
            mx_msg.extend_from_slice(b"MX");
            mx_msg.extend_from_slice(&msg);
            if !verify_ed25519_sig(issuer, &mx_msg, sig_b64)? {
                bail!("refused:attest-sig-invalid: detached Ed25519-MX signature does not verify");
            }
            CapSig {
                alg: "ed25519-mx".to_string(),
                kid: format!("algo:{issuer}"),
                pubkey: None,
                sig: sig_b64.to_string(),
            }
        }
        "ml-dsa-65" => {
            let pk_b64 = pubkey_b64.ok_or_else(|| {
                anyhow!("--pubkey <base64url> is required when attaching an ml-dsa-65 signature")
            })?;
            let ed_pk = algorand_address_to_pubkey(issuer)?;
            let pk_bytes = base64url_decode(pk_b64)?;
            let expected_kid = hybrid_key_id(&ed_pk, &pk_bytes);
            let payload_kid = token
                .payload
                .get("issuer_key_id")
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    anyhow!("ml-dsa-65 signature requires signed issuer_key_id in payload")
                })?;
            if payload_kid != expected_kid {
                bail!(
                    "refused:attest-sig-invalid: ml-dsa-65 pubkey does not match signed issuer_key_id"
                );
            }
            if !mldsa_verify_bytes(pk_b64, sig_b64, &msg, PQ_DOMAIN_CAP_V2)? {
                bail!("refused:attest-sig-invalid: detached ML-DSA-65 signature does not verify");
            }
            CapSig {
                alg: "ml-dsa-65".to_string(),
                kid: mldsa_kid(&pk_bytes),
                pubkey: Some(pk_b64.to_string()),
                sig: sig_b64.to_string(),
            }
        }
        _ => unreachable!(),
    };

    let sigs = token.signatures.get_or_insert_with(Vec::new);
    sigs.retain(|s| s.alg != alg);
    sigs.push(entry);
    crate::records::print_json(&serde_json::to_value(&token)?)
}

#[allow(clippy::too_many_arguments)]
fn cmd_delegate(
    parent_path: &Path,
    key_path: &Path,
    subject: &str,
    mut actions: Vec<String>,
    mut paths: Vec<String>,
    ttl: u64,
    can_delegate: bool,
    note: &str,
    now: u64,
) -> Result<()> {
    let _ = algorand_address_to_pubkey(subject)
        .with_context(|| "invalid --subject Algorand address")?;
    reject_unshowable("--note", note)?;
    for a in &actions {
        reject_unshowable("--action", a)?;
    }
    for p in &paths {
        reject_unshowable("--path", p)?;
    }
    let parent_text =
        std::fs::read_to_string(parent_path).with_context(|| "could not read --parent file")?;
    let parent_val: Value = serde_json::from_str(&parent_text)?;
    let parent_token: CapToken = if parent_val.is_array() {
        let chain: Vec<CapToken> = serde_json::from_value(parent_val)?;
        chain
            .into_iter()
            .last()
            .ok_or_else(|| anyhow!("parent chain array is empty"))?
    } else {
        serde_json::from_value(parent_val)?
    };
    let loaded = load_key(key_path)?;
    actions.sort();
    actions.dedup();
    paths.sort();
    paths.dedup();
    let repo = parent_token
        .payload
        .pointer("/scope/repo")
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("parent missing scope.repo"))?;
    let quest = parent_token
        .payload
        .pointer("/scope/quest")
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("parent missing scope.quest"))?;
    let intent_digest = parent_token
        .payload
        .get("intent_digest")
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("parent missing intent_digest"))?;
    let parent_is_v2 =
        parent_token.payload.get("version").and_then(Value::as_str) == Some("corvid-cap/v2");
    let use_v2 = parent_is_v2 || loaded.pq_signing.is_some();
    let version = if use_v2 {
        "corvid-cap/v2"
    } else {
        "corvid-cap/v1"
    };
    let mut payload = json!({
        "version": version,
        "kind": "delegation",
        "id": random_uuid_v4()?,
        "parent_digest": token_digest(&parent_token)?,
        "issuer": loaded.address,
        "subject": subject,
        "scope": {
            "repo": repo,
            "quest": quest,
            "actions": actions,
            "paths": paths
        },
        "intent_digest": intent_digest,
        "issued_at": now,
        "expires_at": now.saturating_add(ttl),
        "can_delegate": can_delegate,
        "note": note
    });
    if let Some(kid) = &loaded.key_id
        && let Some(obj) = payload.as_object_mut()
    {
        obj.insert("issuer_key_id".to_string(), json!(kid));
    }
    let token = if use_v2 {
        sign_token_v2(payload, &loaded)?
    } else {
        sign_token_v1(payload, &loaded)
    };
    crate::records::print_json(&serde_json::to_value(&token)?)
}

fn load_repo_revocations(root: &Path, cli_revoked: &[String]) -> Result<BTreeSet<String>> {
    let mut set: BTreeSet<String> = cli_revoked.iter().cloned().collect();
    let rev_path = root.join(".chough").join("trust").join("revocations.json");
    if rev_path.is_file() {
        let text = std::fs::read_to_string(&rev_path)
            .with_context(|| "could not read .chough/trust/revocations.json")?;
        let rf: RevocationFile = serde_json::from_str(&text)
            .with_context(|| "invalid JSON in .chough/trust/revocations.json")?;
        for addr in rf.revoked {
            set.insert(addr);
        }
    }
    Ok(set)
}

#[allow(clippy::too_many_arguments)]
fn verify_chain(
    chain: &[CapToken],
    trusted_human: &str,
    policy: &str,
    required_repo: Option<&str>,
    required_action: Option<&str>,
    required_path: Option<&str>,
    revoked: &BTreeSet<String>,
    now_seconds: u64,
) -> std::result::Result<Value, String> {
    if !matches!(policy, "classical" | "hybrid") {
        return Err(format!(
            "invalid --policy '{policy}': expected classical or hybrid"
        ));
    }
    if chain.is_empty() {
        return Err("empty capability chain".to_string());
    }
    let root = &chain[0];
    if root.payload.get("kind").and_then(Value::as_str) != Some("root") {
        return Err("chain[0] must be a root approval".to_string());
    }
    let root_issuer = root
        .payload
        .get("issuer")
        .and_then(Value::as_str)
        .unwrap_or("");
    if root_issuer != trusted_human {
        return Err(format!(
            "untrusted root issuer: expected human {trusted_human}, got {root_issuer}"
        ));
    }
    let max_depth = root
        .payload
        .get("max_depth")
        .and_then(Value::as_u64)
        .unwrap_or(0) as usize;
    if chain.len() - 1 > max_depth {
        return Err(format!(
            "delegation depth {} exceeds root max_depth {max_depth}",
            chain.len() - 1
        ));
    }

    let mut all_pq_verified = true;

    for (i, token) in chain.iter().enumerate() {
        let p = &token.payload;
        let version = p.get("version").and_then(Value::as_str).unwrap_or("");
        if !matches!(version, "corvid-cap/v1" | "corvid-cap/v2") {
            return Err(format!("hop {i}: unsupported version {version}"));
        }
        let issuer = p.get("issuer").and_then(Value::as_str).unwrap_or("");
        let subject = p.get("subject").and_then(Value::as_str).unwrap_or("");
        if let Err(e) = algorand_address_to_pubkey(subject) {
            return Err(format!("hop {i}: invalid subject address ({e})"));
        }
        if revoked.contains(issuer) {
            return Err(format!("hop {i}: issuer {issuer} is revoked"));
        }
        if revoked.contains(subject) {
            return Err(format!("hop {i}: subject {subject} is revoked"));
        }
        match verify_token_signatures(token) {
            Ok((has_ed, has_pq)) => {
                if !has_ed {
                    return Err(format!("hop {i}: missing required Ed25519 signature"));
                }
                if !has_pq {
                    all_pq_verified = false;
                    if policy == "hybrid" {
                        return Err(format!(
                            "hop {i}: hybrid policy requires ML-DSA-65 signature alongside Ed25519"
                        ));
                    }
                }
            }
            Err(e) => return Err(format!("hop {i}: {e}")),
        }
        let expires_at = p.get("expires_at").and_then(Value::as_u64).unwrap_or(0);
        if now_seconds > expires_at {
            return Err(format!(
                "hop {i}: capability expired at {expires_at} (now {now_seconds})"
            ));
        }
        if i > 0 {
            let prev = &chain[i - 1];
            let pp = &prev.payload;
            if p.get("kind").and_then(Value::as_str) != Some("delegation") {
                return Err(format!("hop {i}: expected kind=delegation"));
            }
            if pp.get("can_delegate").and_then(Value::as_bool) != Some(true) {
                let prev_subj = pp.get("subject").and_then(Value::as_str).unwrap_or("");
                return Err(format!(
                    "hop {i}: parent {prev_subj} is not allowed to delegate"
                ));
            }
            if issuer != pp.get("subject").and_then(Value::as_str).unwrap_or("") {
                return Err(format!(
                    "hop {i}: broken subject link (issuer != previous subject)"
                ));
            }
            let expected_parent = token_digest(prev).map_err(|e| e.to_string())?;
            if p.get("parent_digest").and_then(Value::as_str) != Some(expected_parent.as_str()) {
                return Err(format!("hop {i}: parent_digest mismatch (chain tampered)"));
            }
            if p.get("intent_digest") != pp.get("intent_digest") {
                return Err(format!("hop {i}: intent_digest mutated across delegation"));
            }
            let prev_exp = pp.get("expires_at").and_then(Value::as_u64).unwrap_or(0);
            if expires_at > prev_exp {
                return Err(format!(
                    "hop {i}: cannot extend expiry beyond parent ({expires_at} > {prev_exp})"
                ));
            }
            if p.pointer("/scope/repo") != pp.pointer("/scope/repo")
                || p.pointer("/scope/quest") != pp.pointer("/scope/quest")
            {
                return Err(format!("hop {i}: repo/quest escalation blocked"));
            }
            let parent_actions = str_array(pp.pointer("/scope/actions"));
            let child_actions = str_array(p.pointer("/scope/actions"));
            for act in &child_actions {
                if !parent_actions.contains(act) {
                    return Err(format!(
                        "hop {i}: action escalation blocked ('{act}' not in parent)"
                    ));
                }
            }
            let parent_paths = str_array(pp.pointer("/scope/paths"));
            let child_paths = str_array(p.pointer("/scope/paths"));
            for cp in &child_paths {
                if !parent_paths.iter().any(|pp| path_covers(pp, cp)) {
                    return Err(format!("hop {i}: path escalation blocked ({cp})"));
                }
            }
        }
    }

    let leaf = &chain[chain.len() - 1].payload;
    if let Some(repo) = required_repo
        && leaf.pointer("/scope/repo").and_then(Value::as_str) != Some(repo)
    {
        return Err("leaf repo does not match required --repo".to_string());
    }
    if let Some(act) = required_action {
        let leaf_actions = str_array(leaf.pointer("/scope/actions"));
        if !leaf_actions.iter().any(|a| a == act) {
            return Err("leaf does not authorize required --action".to_string());
        }
    }
    if let Some(path) = required_path {
        let leaf_paths = str_array(leaf.pointer("/scope/paths"));
        if !leaf_paths.iter().any(|pp| path_covers(pp, path)) {
            return Err("leaf does not authorize required --path".to_string());
        }
    }

    Ok(json!({
        "ok": true,
        "root_human": root_issuer,
        "leaf_subject": leaf.get("subject").and_then(Value::as_str).unwrap_or(""),
        "intent_digest": root.payload.get("intent_digest").and_then(Value::as_str).unwrap_or(""),
        "hops": chain.len(),
        "policy": policy,
        "pq_verified": all_pq_verified
    }))
}

fn str_array(val: Option<&Value>) -> Vec<String> {
    val.and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(ToString::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// Result of offline capability-chain verification for an authenticated gate close (#571).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct VerifiedGateChain {
    /// Highest capability version in the verified chain (`corvid-cap/v1` or `corvid-cap/v2`).
    pub(super) version: String,
    /// Full 64-hex-char SHA-256 chain digest (same commitment hash as `anchor-note`).
    pub(super) chain_digest: String,
    /// Whether every hop carried a valid ML-DSA-65 signature alongside Ed25519.
    pub(super) pq_verified: bool,
}

impl VerifiedGateChain {
    /// Short 12-hex-char prefix of the chain digest for human-readable decision text.
    pub(super) fn short_digest(&self) -> &str {
        &self.chain_digest[..self.chain_digest.len().min(12)]
    }

    /// Provenance phrase used in gate decision text and approval notes.
    pub(super) fn provenance_phrase(&self) -> String {
        format!(
            "authenticated via {} (chain {})",
            self.version,
            self.short_digest()
        )
    }
}

/// Verify a `corvid-cap/v1` or `corvid-cap/v2` capability chain file offline against
/// `trusted_human_pubkey` (checking root issuer, signatures, expiry, delegation scope,
/// and `.chough/trust/revocations.json`) and return its version and chain digest (#571).
/// Accepts either a JSON array `[root, ..., leaf]` or a single root token JSON object.
pub(super) fn verify_gate_chain(
    root: &Path,
    chain_path: &Path,
    trusted_human_pubkey: &str,
    policy: &str,
) -> Result<VerifiedGateChain> {
    let text = std::fs::read_to_string(chain_path)
        .with_context(|| "could not read --attest-chain file")?;
    let val: Value =
        serde_json::from_str(&text).with_context(|| "invalid JSON in --attest-chain file")?;
    let chain: Vec<CapToken> = if val.is_array() {
        serde_json::from_value(val).with_context(|| "invalid capability chain array")?
    } else {
        vec![serde_json::from_value(val).with_context(|| "invalid capability token")?]
    };
    let revoked = load_repo_revocations(root, &[])?;
    let report = verify_chain(
        &chain,
        trusted_human_pubkey,
        policy,
        None,
        None,
        None,
        &revoked,
        unix_now(),
    )
    .map_err(|reason| anyhow!("{reason}"))?;

    let mut digests = Vec::with_capacity(chain.len());
    let mut any_v2 = false;
    for token in &chain {
        digests.push(token_digest(token)?);
        if token.payload.get("version").and_then(Value::as_str) == Some("corvid-cap/v2") {
            any_v2 = true;
        }
    }
    let chain_digest = sha256_hex(digests.join(":").as_bytes());
    let version = if any_v2 {
        "corvid-cap/v2".to_string()
    } else {
        "corvid-cap/v1".to_string()
    };
    let pq_verified = report
        .get("pq_verified")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    Ok(VerifiedGateChain {
        version,
        chain_digest,
        pq_verified,
    })
}

#[allow(clippy::too_many_arguments)]
fn cmd_verify_chain(
    root: &Path,
    chain_path: &Path,
    trusted_human: &str,
    policy: &str,
    repo: Option<&str>,
    action: Option<&str>,
    path: Option<&str>,
    revoked_list: &[String],
    now: u64,
) -> Result<()> {
    let text =
        std::fs::read_to_string(chain_path).with_context(|| "could not read --chain file")?;
    let chain: Vec<CapToken> = serde_json::from_str(&text)?;
    let revoked = load_repo_revocations(root, revoked_list)?;
    match verify_chain(
        &chain,
        trusted_human,
        policy,
        repo,
        action,
        path,
        &revoked,
        now,
    ) {
        Ok(report) => crate::records::print_json(&report),
        Err(reason) => {
            crate::records::print_json(&json!({ "ok": false, "reason": reason }))?;
            bail!("refused:attest-chain-invalid: {reason}");
        }
    }
}

fn cmd_anchor_note(chain_path: &Path) -> Result<()> {
    let text =
        std::fs::read_to_string(chain_path).with_context(|| "could not read --chain file")?;
    let chain: Vec<CapToken> = serde_json::from_str(&text)?;
    let mut digests = Vec::with_capacity(chain.len());
    let mut any_v2 = false;
    let mut all_hybrid = !chain.is_empty();
    for token in &chain {
        digests.push(token_digest(token)?);
        let is_v2 = token.payload.get("version").and_then(Value::as_str) == Some("corvid-cap/v2");
        if is_v2 {
            any_v2 = true;
            let has_pq = token
                .signatures
                .as_ref()
                .is_some_and(|s| s.iter().any(|entry| entry.alg == "ml-dsa-65"));
            if !has_pq {
                all_hybrid = false;
            }
        } else {
            all_hybrid = false;
        }
    }
    let chain_hash = sha256_hex(digests.join(":").as_bytes());
    let note_text = if any_v2 {
        let suite = if all_hybrid { "h1" } else { "e0" };
        format!("corvid-attest/v2:{suite}:{chain_hash}")
    } else {
        format!("corvid-attest/v1:{chain_hash}")
    };
    crate::records::print_json(&json!({
        "note": note_text,
        "chain_hash": chain_hash,
        "bytes": note_text.len()
    }))
}

// MARK: - Commit attestations (`refs/notes/attest`)

fn commit_signable_payload(rec: &CommitAttestationRecord) -> Value {
    let mut map = serde_json::Map::new();
    map.insert("commit".into(), json!(rec.commit));
    map.insert("reviewer".into(), json!(rec.reviewer));
    map.insert("verdict".into(), json!(rec.verdict));
    map.insert("confidence".into(), json!(rec.confidence));
    map.insert("tests_passed".into(), json!(rec.tests_passed));
    map.insert("human_approved".into(), json!(rec.human_approved));
    if let Some(cd) = &rec.chain_digest {
        map.insert("chain_digest".into(), json!(cd));
    }
    map.insert("note".into(), json!(rec.note));
    map.insert("timestamp".into(), json!(rec.timestamp));
    map.insert("public_key".into(), json!(rec.public_key));
    if let Some(pq_alg) = &rec.pq_alg {
        map.insert("pq_alg".into(), json!(pq_alg));
    }
    if let Some(pq_pk) = &rec.pq_public_key {
        map.insert("pq_public_key".into(), json!(pq_pk));
    }
    Value::Object(map)
}

fn git_rev_parse(root: &Path, rev: &str) -> Result<String> {
    if let Some(held) = crate::leaks::unshowable(rev) {
        bail!("refused:leak: --commit holds {held}");
    }
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--verify", rev])
        .output()
        .context("failed to invoke git rev-parse")?;
    if !output.status.success() {
        bail!(
            "git rev-parse failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

#[allow(clippy::too_many_arguments)]
fn cmd_sign(
    root: &Path,
    commit_rev: &str,
    key_path: &Path,
    reviewer: &str,
    verdict: &str,
    confidence: f64,
    tests_passed: bool,
    human_approved: bool,
    chain_digest: Option<String>,
    note: &str,
) -> Result<()> {
    if !matches!(verdict, "proceed" | "review" | "block") {
        bail!("invalid --verdict: expected proceed, review, or block");
    }
    reject_unshowable("--reviewer", reviewer)?;
    reject_unshowable("--note", note)?;
    if let Some(cd) = &chain_digest {
        reject_unshowable("--chain-digest", cd)?;
    }
    if !(0.0..=1.0).contains(&confidence) {
        bail!("invalid --confidence {confidence}: expected 0.0..=1.0");
    }
    let commit = git_rev_parse(root, commit_rev)?;
    let loaded = load_key(key_path)?;
    let mut rec = CommitAttestationRecord {
        commit: commit.clone(),
        reviewer: reviewer.to_string(),
        verdict: verdict.to_string(),
        confidence,
        tests_passed,
        human_approved,
        chain_digest,
        note: note.to_string(),
        timestamp: unix_now(),
        public_key: loaded.address.clone(),
        signature: String::new(),
        pq_alg: loaded.pq_signing.as_ref().map(|_| "ml-dsa-65".to_string()),
        pq_public_key: loaded.pq_pubkey_b64.clone(),
        pq_signature: None,
    };
    let canonical = canonical_json(&commit_signable_payload(&rec));
    let sig: Signature = loaded.ed_signing.sign(canonical.as_bytes());
    rec.signature = base64url_encode(&sig.to_bytes());
    if let Some(pq_sk) = &loaded.pq_signing {
        let pq_sig = pq_sk
            .expanded_key()
            .sign_deterministic(canonical.as_bytes(), PQ_DOMAIN_COMMIT)
            .map_err(|e| anyhow!("ML-DSA-65 commit signing failed: {e}"))?;
        rec.pq_signature = Some(base64url_encode(pq_sig.encode().as_slice()));
    }
    let line = serde_json::to_string(&rec)?;

    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["notes", "--ref=attest", "append", "-m", &line, &commit])
        .output()
        .context("failed to invoke git notes append")?;
    if !out.status.success() {
        bail!(
            "git notes append failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        );
    }
    crate::records::print_json(&serde_json::to_value(&rec)?)
}

fn cmd_verify(
    root: &Path,
    commit_rev: &str,
    trusted_signer: Option<&str>,
    policy: &str,
) -> Result<()> {
    if !matches!(policy, "classical" | "hybrid") {
        bail!("invalid --policy: expected classical or hybrid");
    }
    let commit = git_rev_parse(root, commit_rev)?;
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["notes", "--ref=attest", "show", &commit])
        .output()
        .context("failed to invoke git notes show")?;
    if !out.status.success() {
        let report = json!({
            "commit": commit,
            "passed": false,
            "checked": 0,
            "policy": policy,
            "violations": ["no attestation note found in refs/notes/attest"]
        });
        crate::records::print_json(&report)?;
        bail!("refused:attest-verify-failed: no attestation note found for {commit}");
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut checked = 0usize;
    let mut violations: Vec<String> = Vec::new();
    let mut matched_trusted = trusted_signer.is_none();

    for raw_line in text.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        checked += 1;
        let rec: CommitAttestationRecord = match serde_json::from_str(line) {
            Ok(r) => r,
            Err(e) => {
                violations.push(format!("record {checked}: invalid JSON ({e})"));
                continue;
            }
        };
        if rec.commit != commit {
            violations.push(format!(
                "record {checked}: commit mismatch (note bound to {}, verified against {commit})",
                rec.commit
            ));
        }
        let pubkey_bytes = match algorand_address_to_pubkey(&rec.public_key) {
            Ok(pk) => pk,
            Err(e) => {
                violations.push(format!("record {checked}: invalid signer public_key ({e})"));
                continue;
            }
        };
        let verifying_key = match VerifyingKey::from_bytes(&pubkey_bytes) {
            Ok(vk) => vk,
            Err(e) => {
                violations.push(format!("record {checked}: invalid Ed25519 key ({e})"));
                continue;
            }
        };
        let sig_bytes = match base64url_decode(&rec.signature) {
            Ok(b) if b.len() == 64 => b,
            _ => {
                violations.push(format!("record {checked}: malformed signature encoding"));
                continue;
            }
        };
        let mut sig_arr = [0u8; 64];
        sig_arr.copy_from_slice(&sig_bytes);
        let sig = Signature::from_bytes(&sig_arr);
        let canonical = canonical_json(&commit_signable_payload(&rec));
        if verifying_key.verify(canonical.as_bytes(), &sig).is_err() {
            violations.push(format!(
                "record {checked}: Ed25519 signature verification failed (tampered note)"
            ));
            continue;
        }

        // Verify PQ signature when present or required by hybrid policy.
        match (&rec.pq_alg, &rec.pq_public_key, &rec.pq_signature) {
            (Some(alg), Some(pq_pk), Some(pq_sig)) => {
                if alg != "ml-dsa-65" {
                    violations.push(format!("record {checked}: unsupported pq_alg '{alg}'"));
                    continue;
                }
                match mldsa_verify_bytes(pq_pk, pq_sig, canonical.as_bytes(), PQ_DOMAIN_COMMIT) {
                    Ok(true) => {}
                    Ok(false) => {
                        violations.push(format!(
                            "record {checked}: ML-DSA-65 signature verification failed (tampered note)"
                        ));
                        continue;
                    }
                    Err(e) => {
                        violations.push(format!("record {checked}: invalid ML-DSA-65 field ({e})"));
                        continue;
                    }
                }
            }
            (None, None, None) => {
                if policy == "hybrid" {
                    violations.push(format!(
                        "record {checked}: hybrid policy requires ML-DSA-65 signature alongside Ed25519"
                    ));
                    continue;
                }
            }
            _ => {
                violations.push(format!(
                    "record {checked}: incomplete PQ signature fields (pq_alg/pq_public_key/pq_signature)"
                ));
                continue;
            }
        }

        if let Some(wanted) = trusted_signer
            && rec.public_key == wanted
        {
            matched_trusted = true;
        }
    }

    if checked == 0 {
        violations.push("attestation note is empty".to_string());
    }
    if !matched_trusted {
        violations.push("no valid attestation signed by required --trusted-signer".to_string());
    }

    let passed = violations.is_empty();
    crate::records::print_json(&json!({
        "commit": commit,
        "passed": passed,
        "checked": checked,
        "policy": policy,
        "violations": violations
    }))?;
    if !passed {
        bail!(
            "refused:attest-verify-failed: {} violation(s) on {commit}",
            violations.len()
        );
    }
    Ok(())
}
