//! Algorand-native Ed25519 identities, delegated capability chains (`corvid-cap/v1`),
//! Algorand MainNet anchor notes, and tamper-checked commit attestations (`refs/notes/attest`)
//! (REQ-cli-091, REQ-records-018).

use anyhow::{Context, Result, anyhow, bail};
use clap::Subcommand;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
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

#[derive(Subcommand)]
pub(super) enum AttestCommand {
    /// Generate an Ed25519 keypair with a 58-character Algorand address.
    Keygen {
        /// Where to write the private key file (mode 0600 on Unix).
        #[arg(long)]
        key: PathBuf,
        /// Optional human or agent label stored in the key file.
        #[arg(long, default_value = "")]
        label: String,
    },
    /// Sign a root human approval capability (`corvid-cap/v1`) for an orchestrator wallet.
    Approve {
        /// Path to the human's Ed25519 key file.
        #[arg(long)]
        key: PathBuf,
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
    /// Narrow and delegate a child capability from a parent token to a downstream agent.
    Delegate {
        /// Path to the parent token JSON file (or a chain JSON array; the last token is used).
        #[arg(long)]
        parent: PathBuf,
        /// Path to the delegator's Ed25519 key file.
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
    /// Verify a `corvid-cap/v1` capability chain offline against a trusted human address.
    VerifyChain {
        /// Path to the JSON array of capability tokens `[root, ..., leaf]`.
        #[arg(long)]
        chain: PathBuf,
        /// Trusted human root Algorand address.
        #[arg(long)]
        trusted_human: String,
        /// Required repository match.
        #[arg(long)]
        repo: Option<String>,
        /// Required action authorization.
        #[arg(long)]
        action: Option<String>,
        /// Required path authorization.
        #[arg(long)]
        path: Option<String>,
        /// Revoked Algorand address (repeatable).
        #[arg(long = "revoked")]
        revoked: Vec<String>,
        /// Optional Unix timestamp override for deterministic tests.
        #[arg(long)]
        now: Option<u64>,
    },
    /// Compute the deterministic 81-byte `corvid-attest/v1:<sha256>` Algorand MainNet anchor note.
    AnchorNote {
        /// Path to the JSON array of capability tokens `[root, ..., leaf]`.
        #[arg(long)]
        chain: PathBuf,
    },
    /// Sign a commit attestation with Ed25519 and store it in `refs/notes/attest`.
    Sign {
        /// Commit SHA or revision (default HEAD).
        #[arg(long, default_value = "HEAD")]
        commit: String,
        /// Path to the signer's Ed25519 key file.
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
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct KeyFile {
    version: String,
    label: String,
    address: String,
    seed_hex: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct CapToken {
    payload: Value,
    sig: String,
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
}

pub(super) fn run(root: &Path, command: AttestCommand) -> Result<()> {
    match command {
        AttestCommand::Keygen { key, label } => cmd_keygen(&key, &label),
        AttestCommand::Approve {
            key,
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
            &key,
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
            repo,
            action,
            path,
            revoked,
            now,
        } => cmd_verify_chain(
            &chain,
            &trusted_human,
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
        } => cmd_verify(root, &commit, trusted_signer.as_deref()),
    }
}

// MARK: - Algorand Ed25519 address codec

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

// MARK: - Key management

fn load_key(path: &Path) -> Result<(SigningKey, String)> {
    let text = std::fs::read_to_string(path).with_context(|| "could not read signing key file")?;
    let kf: KeyFile =
        serde_json::from_str(&text).with_context(|| "invalid signing key file JSON")?;
    let seed_vec = hex_decode(&kf.seed_hex)?;
    if seed_vec.len() != 32 {
        bail!("invalid signing key seed length");
    }
    let mut seed = [0u8; 32];
    seed.copy_from_slice(&seed_vec);
    let signing_key = SigningKey::from_bytes(&seed);
    let derived = pubkey_to_algorand_address(signing_key.verifying_key().as_bytes());
    if derived != kf.address {
        bail!("signing key file address does not match Ed25519 public key");
    }
    Ok((signing_key, derived))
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

fn cmd_keygen(key_path: &Path, label: &str) -> Result<()> {
    reject_unshowable("--label", label)?;
    refuse_key_path(key_path)?;
    let mut seed = [0u8; 32];
    getrandom::fill(&mut seed).map_err(|e| anyhow!("failed to read OS randomness: {e}"))?;
    let signing_key = SigningKey::from_bytes(&seed);
    let address = pubkey_to_algorand_address(signing_key.verifying_key().as_bytes());
    let key_file = KeyFile {
        version: "corvid-key/v1".to_string(),
        label: label.to_string(),
        address: address.clone(),
        seed_hex: hex_encode(&seed),
    };
    if let Some(parent) = key_path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    let mut serialized = serde_json::to_string_pretty(&key_file)?;
    serialized.push('\n');
    #[cfg(unix)]
    {
        use std::io::Write as _;
        use std::os::unix::fs::OpenOptionsExt;
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(key_path)?;
        file.write_all(serialized.as_bytes())?;
    }
    #[cfg(not(unix))]
    {
        use std::io::Write as _;
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(key_path)?
            .write_all(serialized.as_bytes())?;
    }
    crate::records::print_json(&json!({
        "version": "corvid-key/v1",
        "label": label,
        "address": address
    }))
}

// MARK: - Capability tokens & chain verification (`corvid-cap/v1`)

fn sign_token(payload: Value, signing_key: &SigningKey) -> CapToken {
    let canonical = canonical_json(&payload);
    let sig: Signature = signing_key.sign(canonical.as_bytes());
    CapToken {
        payload,
        sig: base64url_encode(&sig.to_bytes()),
    }
}

fn verify_token_signature(token: &CapToken) -> Result<bool> {
    let issuer = token
        .payload
        .get("issuer")
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("missing issuer"))?;
    let pubkey_bytes = algorand_address_to_pubkey(issuer)?;
    let verifying_key = VerifyingKey::from_bytes(&pubkey_bytes)
        .map_err(|e| anyhow!("invalid Ed25519 verifying key: {e}"))?;
    let sig_bytes = base64url_decode(&token.sig)?;
    if sig_bytes.len() != 64 {
        return Ok(false);
    }
    let mut arr = [0u8; 64];
    arr.copy_from_slice(&sig_bytes);
    let sig = Signature::from_bytes(&arr);
    let canonical = canonical_json(&token.payload);
    Ok(verifying_key.verify(canonical.as_bytes(), &sig).is_ok())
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
    key_path: &Path,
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
    let (signing_key, issuer) = load_key(key_path)?;
    actions.sort();
    actions.dedup();
    paths.sort();
    paths.dedup();
    let payload = json!({
        "version": "corvid-cap/v1",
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
    let token = sign_token(payload, &signing_key);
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
    let (signing_key, issuer) = load_key(key_path)?;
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
    let payload = json!({
        "version": "corvid-cap/v1",
        "kind": "delegation",
        "id": random_uuid_v4()?,
        "parent_digest": token_digest(&parent_token)?,
        "issuer": issuer,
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
    let token = sign_token(payload, &signing_key);
    crate::records::print_json(&serde_json::to_value(&token)?)
}

fn verify_chain(
    chain: &[CapToken],
    trusted_human: &str,
    required_repo: Option<&str>,
    required_action: Option<&str>,
    required_path: Option<&str>,
    revoked: &BTreeSet<String>,
    now_seconds: u64,
) -> std::result::Result<Value, String> {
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

    for (i, token) in chain.iter().enumerate() {
        let p = &token.payload;
        let version = p.get("version").and_then(Value::as_str).unwrap_or("");
        if version != "corvid-cap/v1" {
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
        match verify_token_signature(token) {
            Ok(true) => {}
            Ok(false) => {
                return Err(format!(
                    "hop {i}: Ed25519 signature verification failed (tampered)"
                ));
            }
            Err(e) => return Err(format!("hop {i}: invalid key or signature ({e})")),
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
        "hops": chain.len()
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

fn cmd_verify_chain(
    chain_path: &Path,
    trusted_human: &str,
    repo: Option<&str>,
    action: Option<&str>,
    path: Option<&str>,
    revoked_list: &[String],
    now: u64,
) -> Result<()> {
    let text =
        std::fs::read_to_string(chain_path).with_context(|| "could not read --chain file")?;
    let chain: Vec<CapToken> = serde_json::from_str(&text)?;
    let revoked: BTreeSet<String> = revoked_list.iter().cloned().collect();
    match verify_chain(&chain, trusted_human, repo, action, path, &revoked, now) {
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
    for token in &chain {
        digests.push(token_digest(token)?);
    }
    let chain_hash = sha256_hex(digests.join(":").as_bytes());
    let note_text = format!("corvid-attest/v1:{chain_hash}");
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
    let (signing_key, address) = load_key(key_path)?;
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
        public_key: address,
        signature: String::new(),
    };
    let canonical = canonical_json(&commit_signable_payload(&rec));
    let sig: Signature = signing_key.sign(canonical.as_bytes());
    rec.signature = base64url_encode(&sig.to_bytes());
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

fn cmd_verify(root: &Path, commit_rev: &str, trusted_signer: Option<&str>) -> Result<()> {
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
