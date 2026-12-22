mod common;

use serde_json::Value;
use std::path::Path;
use std::process::Command;
use tempfile::TempDir;

fn chough_bin() -> &'static str {
    env!("CARGO_BIN_EXE_chough")
}

fn run_chough(root: &Path, args: &[&str]) -> std::process::Output {
    Command::new(chough_bin())
        .arg("--root")
        .arg(root)
        .args(args)
        .output()
        .expect("run chough")
}

fn json_stdout(output: &std::process::Output) -> Value {
    let text = String::from_utf8_lossy(&output.stdout);
    serde_json::from_str(&text).unwrap_or_else(|e| {
        panic!(
            "expected JSON stdout ({e}):\nstdout: {text}\nstderr: {}",
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

fn keygen(root: &Path, key_path: &Path, label: &str) -> String {
    let out = run_chough(
        root,
        &[
            "attest",
            "keygen",
            "--key",
            key_path.to_str().unwrap(),
            "--label",
            label,
        ],
    );
    assert!(
        out.status.success(),
        "keygen failed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let val = json_stdout(&out);
    let addr = val["address"].as_str().unwrap().to_string();
    assert_eq!(addr.len(), 58, "expected 58-char Algorand address: {addr}");
    addr
}

#[test]
fn three_hop_delegation_chain_verifies_offline_and_blocks_all_attacks() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let now = "1797870000";

    let leif_key = root.join("leif.key");
    let orch_key = root.join("orch.key");
    let coord_key = root.join("coord.key");
    let worker_key = root.join("worker.key");
    let rogue_key = root.join("rogue.key");

    let leif_addr = keygen(root, &leif_key, "leif");
    let orch_addr = keygen(root, &orch_key, "t1x6");
    let coord_addr = keygen(root, &coord_key, "t29v");
    let worker_addr = keygen(root, &worker_key, "qwen4-f1");
    let rogue_addr = keygen(root, &rogue_key, "rogue");

    // 1. Human root approval
    let root_out = run_chough(
        root,
        &[
            "attest",
            "approve",
            "--key",
            leif_key.to_str().unwrap(),
            "--subject",
            &orch_addr,
            "--repo",
            "CorvidLabs/wyvern",
            "--quest",
            "q-25",
            "--action",
            "read",
            "--action",
            "write",
            "--action",
            "test",
            "--path",
            "godot/**",
            "--intent",
            "Approve Wyvern A3 mob + combat",
            "--ttl",
            "3600",
            "--can-delegate",
            "true",
            "--max-depth",
            "3",
            "--now",
            now,
        ],
    );
    assert!(root_out.status.success());
    let root_tok = json_stdout(&root_out);
    let root_file = root.join("root.json");
    std::fs::write(&root_file, serde_json::to_string(&root_tok).unwrap()).unwrap();

    // 2. Orch -> Coord
    let coord_out = run_chough(
        root,
        &[
            "attest",
            "delegate",
            "--parent",
            root_file.to_str().unwrap(),
            "--key",
            orch_key.to_str().unwrap(),
            "--subject",
            &coord_addr,
            "--action",
            "read",
            "--action",
            "write",
            "--path",
            "godot/mob.gd",
            "--path",
            "godot/mob.tscn",
            "--ttl",
            "2400",
            "--can-delegate",
            "true",
            "--now",
            now,
        ],
    );
    assert!(coord_out.status.success());
    let coord_tok = json_stdout(&coord_out);
    let coord_file = root.join("coord.json");
    std::fs::write(&coord_file, serde_json::to_string(&coord_tok).unwrap()).unwrap();

    // 3. Coord -> Worker (can_delegate=false)
    let worker_out = run_chough(
        root,
        &[
            "attest",
            "delegate",
            "--parent",
            coord_file.to_str().unwrap(),
            "--key",
            coord_key.to_str().unwrap(),
            "--subject",
            &worker_addr,
            "--action",
            "write",
            "--path",
            "godot/mob.gd",
            "--ttl",
            "1200",
            "--can-delegate",
            "false",
            "--now",
            now,
        ],
    );
    assert!(worker_out.status.success());
    let worker_tok = json_stdout(&worker_out);

    let chain_file = root.join("chain.json");
    std::fs::write(
        &chain_file,
        serde_json::to_string(&vec![
            root_tok.clone(),
            coord_tok.clone(),
            worker_tok.clone(),
        ])
        .unwrap(),
    )
    .unwrap();

    // Happy path: offline 3-hop verify passes
    let verify_ok = run_chough(
        root,
        &[
            "attest",
            "verify-chain",
            "--chain",
            chain_file.to_str().unwrap(),
            "--trusted-human",
            &leif_addr,
            "--repo",
            "CorvidLabs/wyvern",
            "--action",
            "write",
            "--path",
            "godot/mob.gd",
            "--now",
            now,
        ],
    );
    assert!(
        verify_ok.status.success(),
        "valid chain failed: {}",
        String::from_utf8_lossy(&verify_ok.stderr)
    );
    let ok_json = json_stdout(&verify_ok);
    assert_eq!(ok_json["ok"], true);
    assert_eq!(ok_json["hops"], 3);

    // Anchor note: deterministic 81-byte corvid-attest/v1:<sha256>
    let anchor = run_chough(
        root,
        &[
            "attest",
            "anchor-note",
            "--chain",
            chain_file.to_str().unwrap(),
        ],
    );
    assert!(anchor.status.success());
    let anchor_json = json_stdout(&anchor);
    assert_eq!(anchor_json["bytes"], 81);
    assert!(
        anchor_json["note"]
            .as_str()
            .unwrap()
            .starts_with("corvid-attest/v1:")
    );

    // Attack 1: Path outside worker scope (godot/player.gd)
    let bad_path = run_chough(
        root,
        &[
            "attest",
            "verify-chain",
            "--chain",
            chain_file.to_str().unwrap(),
            "--trusted-human",
            &leif_addr,
            "--action",
            "write",
            "--path",
            "godot/player.gd",
            "--now",
            now,
        ],
    );
    assert!(!bad_path.status.success());

    // Attack 2: Revoked coordinator wallet blocks entire downstream chain
    let revoked = run_chough(
        root,
        &[
            "attest",
            "verify-chain",
            "--chain",
            chain_file.to_str().unwrap(),
            "--trusted-human",
            &leif_addr,
            "--revoked",
            &coord_addr,
            "--now",
            now,
        ],
    );
    assert!(!revoked.status.success());
    assert!(
        String::from_utf8_lossy(&revoked.stderr).contains("revoked"),
        "expected revoked error"
    );

    // Attack 3: Orchestrator forges a root approval as if it were the human
    let forged_root = run_chough(
        root,
        &[
            "attest",
            "approve",
            "--key",
            orch_key.to_str().unwrap(),
            "--subject",
            &worker_addr,
            "--repo",
            "CorvidLabs/wyvern",
            "--quest",
            "q-25",
            "--action",
            "write",
            "--path",
            "godot/mob.gd",
            "--intent",
            "forged",
            "--now",
            now,
        ],
    );
    let forged_chain = root.join("forged.json");
    std::fs::write(
        &forged_chain,
        serde_json::to_string(&vec![json_stdout(&forged_root)]).unwrap(),
    )
    .unwrap();
    let forged_res = run_chough(
        root,
        &[
            "attest",
            "verify-chain",
            "--chain",
            forged_chain.to_str().unwrap(),
            "--trusted-human",
            &leif_addr,
            "--now",
            now,
        ],
    );
    assert!(!forged_res.status.success());
    assert!(String::from_utf8_lossy(&forged_res.stderr).contains("untrusted root issuer"));

    // Attack 4: Action escalation (merge not in parent)
    let esc_act = run_chough(
        root,
        &[
            "attest",
            "delegate",
            "--parent",
            root_file.to_str().unwrap(),
            "--key",
            orch_key.to_str().unwrap(),
            "--subject",
            &coord_addr,
            "--action",
            "merge",
            "--path",
            "godot/mob.gd",
            "--ttl",
            "600",
            "--now",
            now,
        ],
    );
    let esc_chain = root.join("esc.json");
    std::fs::write(
        &esc_chain,
        serde_json::to_string(&vec![root_tok.clone(), json_stdout(&esc_act)]).unwrap(),
    )
    .unwrap();
    let esc_res = run_chough(
        root,
        &[
            "attest",
            "verify-chain",
            "--chain",
            esc_chain.to_str().unwrap(),
            "--trusted-human",
            &leif_addr,
            "--now",
            now,
        ],
    );
    assert!(!esc_res.status.success());
    assert!(String::from_utf8_lossy(&esc_res.stderr).contains("action escalation"));

    // Attack 5: Disallowed re-delegation (worker has can_delegate=false)
    let worker_file = root.join("worker.json");
    std::fs::write(&worker_file, serde_json::to_string(&worker_tok).unwrap()).unwrap();
    let re_del = run_chough(
        root,
        &[
            "attest",
            "delegate",
            "--parent",
            worker_file.to_str().unwrap(),
            "--key",
            worker_key.to_str().unwrap(),
            "--subject",
            &rogue_addr,
            "--action",
            "write",
            "--path",
            "godot/mob.gd",
            "--ttl",
            "300",
            "--now",
            now,
        ],
    );
    let re_chain = root.join("redelegate.json");
    std::fs::write(
        &re_chain,
        serde_json::to_string(&vec![
            root_tok.clone(),
            coord_tok.clone(),
            worker_tok.clone(),
            json_stdout(&re_del),
        ])
        .unwrap(),
    )
    .unwrap();
    let re_res = run_chough(
        root,
        &[
            "attest",
            "verify-chain",
            "--chain",
            re_chain.to_str().unwrap(),
            "--trusted-human",
            &leif_addr,
            "--now",
            now,
        ],
    );
    assert!(!re_res.status.success());
    assert!(String::from_utf8_lossy(&re_res.stderr).contains("not allowed to delegate"));

    // Attack 6: Payload tamper invalidates Ed25519 signature
    let mut tampered = worker_tok.clone();
    tampered["payload"]["scope"]["paths"] = serde_json::json!(["**"]);
    let tamper_chain = root.join("tampered.json");
    std::fs::write(
        &tamper_chain,
        serde_json::to_string(&vec![root_tok, coord_tok, tampered]).unwrap(),
    )
    .unwrap();
    let tamper_res = run_chough(
        root,
        &[
            "attest",
            "verify-chain",
            "--chain",
            tamper_chain.to_str().unwrap(),
            "--trusted-human",
            &leif_addr,
            "--now",
            now,
        ],
    );
    assert!(!tamper_res.status.success());
    assert!(String::from_utf8_lossy(&tamper_res.stderr).contains("signature verification failed"));

    // Attack 7: Path traversal (godot/../src/main.rs) must NOT match godot/**
    let root_only_chain = root.join("root-only.json");
    std::fs::write(
        &root_only_chain,
        serde_json::to_string(&vec![json_stdout(&root_out)]).unwrap(),
    )
    .unwrap();
    let traversal_res = run_chough(
        root,
        &[
            "attest",
            "verify-chain",
            "--chain",
            root_only_chain.to_str().unwrap(),
            "--trusted-human",
            &leif_addr,
            "--action",
            "write",
            "--path",
            "godot/../src/main.rs",
            "--now",
            now,
        ],
    );
    assert!(!traversal_res.status.success());
    assert!(
        String::from_utf8_lossy(&traversal_res.stderr)
            .contains("does not authorize required --path"),
        "expected path traversal refusal: {}",
        String::from_utf8_lossy(&traversal_res.stderr)
    );

    // Attack 8: Non-canonical (lowercase) Algorand address is refused
    let lowercase_subject = coord_addr.to_lowercase();
    let non_canon = run_chough(
        root,
        &[
            "attest",
            "approve",
            "--key",
            leif_key.to_str().unwrap(),
            "--subject",
            &lowercase_subject,
            "--repo",
            "CorvidLabs/wyvern",
            "--quest",
            "q-25",
            "--action",
            "write",
            "--path",
            "godot/**",
            "--intent",
            "non-canonical test",
            "--now",
            now,
        ],
    );
    assert!(!non_canon.status.success());
    assert!(
        String::from_utf8_lossy(&non_canon.stderr).contains("non-canonical"),
        "expected non-canonical error: {}",
        String::from_utf8_lossy(&non_canon.stderr)
    );
}

#[test]
fn commit_attest_sign_verify_and_tamper_always_fails() {
    let dir = TempDir::new().unwrap();
    let repo = dir.path();

    let git = |args: &[&str]| {
        let out = Command::new("git")
            .arg("-C")
            .arg(repo)
            .args(args)
            .output()
            .expect("git");
        assert!(
            out.status.success(),
            "git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&out.stderr)
        );
        out
    };

    git(&["init", "-q"]);
    git(&["config", "user.name", "Test"]);
    git(&["config", "user.email", "test@example.com"]);
    git(&["config", "commit.gpgsign", "false"]);
    std::fs::write(repo.join("lib.rs"), "pub fn ok() {}\n").unwrap();
    git(&["add", "lib.rs"]);
    git(&["commit", "-q", "-m", "init"]);

    // A key never lives in the repository it signs for (#568).
    let keys = TempDir::new().unwrap();
    let key = keys.path().join("signer.key");
    let addr = keygen(repo, &key, "human:leif");

    let signed = run_chough(
        repo,
        &[
            "attest",
            "sign",
            "--commit",
            "HEAD",
            "--key",
            key.to_str().unwrap(),
            "--reviewer",
            "human:0xLeif",
            "--verdict",
            "proceed",
            "--confidence",
            "0.95",
            "--tests-passed",
            "--human-approved",
            "--note",
            "clean diff",
        ],
    );
    assert!(
        signed.status.success(),
        "sign failed: {}",
        String::from_utf8_lossy(&signed.stderr)
    );

    // Valid signature verifies cleanly
    let verify_ok = run_chough(
        repo,
        &[
            "attest",
            "verify",
            "--commit",
            "HEAD",
            "--trusted-signer",
            &addr,
        ],
    );
    assert!(
        verify_ok.status.success(),
        "verify failed: {}",
        String::from_utf8_lossy(&verify_ok.stderr)
    );

    // Tamper the git note: verify MUST exit non-zero even without any policy file!
    let orig_note =
        String::from_utf8_lossy(&git(&["notes", "--ref=attest", "show", "HEAD"]).stdout)
            .to_string();
    let tampered_note = orig_note.replace("clean diff", "forged note");
    assert_ne!(orig_note, tampered_note);
    git(&[
        "notes",
        "--ref=attest",
        "add",
        "-f",
        "-m",
        tampered_note.trim(),
        "HEAD",
    ]);

    let verify_tampered = run_chough(repo, &["attest", "verify", "--commit", "HEAD"]);
    assert!(
        !verify_tampered.status.success(),
        "tampered signed git note MUST fail verify!"
    );
    let report = json_stdout(&verify_tampered);
    assert_eq!(report["passed"], false);
}

#[test]
fn hybrid_mldsa65_chain_anchor_and_commit_verify_and_block_downgrade_or_pq_tamper() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();

    // Generate hybrid Ed25519 + ML-DSA-65 keys for human, orch, and worker
    let leif_key = root.join("leif-pq.json");
    let orch_key = root.join("orch-pq.json");
    let worker_key = root.join("worker-pq.json");
    let classic_key = root.join("classic.json");

    let leif_gen = run_chough(
        root,
        &[
            "attest",
            "keygen",
            "--key",
            leif_key.to_str().unwrap(),
            "--label",
            "human:leif-pq",
            "--alg",
            "ed25519+ml-dsa-65",
        ],
    );
    assert!(
        leif_gen.status.success(),
        "hybrid keygen failed: {}",
        String::from_utf8_lossy(&leif_gen.stderr)
    );
    let leif_json = json_stdout(&leif_gen);
    assert_eq!(leif_json["version"], "corvid-key/v2");
    assert_eq!(leif_json["alg"], "ed25519+ml-dsa-65");
    assert!(
        leif_json["key_id"]
            .as_str()
            .unwrap()
            .starts_with("hybrid:ed25519-mldsa65:")
    );
    let leif_addr = leif_json["address"].as_str().unwrap().to_string();

    let orch_addr = json_stdout(&run_chough(
        root,
        &[
            "attest",
            "keygen",
            "--key",
            orch_key.to_str().unwrap(),
            "--alg",
            "ed25519+ml-dsa-65",
        ],
    ))["address"]
        .as_str()
        .unwrap()
        .to_string();
    let worker_addr = json_stdout(&run_chough(
        root,
        &[
            "attest",
            "keygen",
            "--key",
            worker_key.to_str().unwrap(),
            "--alg",
            "ed25519+ml-dsa-65",
        ],
    ))["address"]
        .as_str()
        .unwrap()
        .to_string();
    let classic_addr = json_stdout(&run_chough(
        root,
        &[
            "attest",
            "keygen",
            "--key",
            classic_key.to_str().unwrap(),
            "--alg",
            "ed25519",
        ],
    ))["address"]
        .as_str()
        .unwrap()
        .to_string();

    let now = "1800000000";
    let root_out = run_chough(
        root,
        &[
            "attest",
            "approve",
            "--key",
            leif_key.to_str().unwrap(),
            "--subject",
            &orch_addr,
            "--repo",
            "CorvidLabs/chough",
            "--quest",
            "pq-v2",
            "--action",
            "read",
            "--action",
            "write",
            "--path",
            "src/**",
            "--intent",
            "Ship hybrid PQ attestations",
            "--ttl",
            "3600",
            "--now",
            now,
        ],
    );
    assert!(root_out.status.success());
    let root_tok = json_stdout(&root_out);
    assert_eq!(root_tok["payload"]["version"], "corvid-cap/v2");
    assert_eq!(root_tok["signatures"].as_array().unwrap().len(), 2);
    let root_file = root.join("root-v2.json");
    std::fs::write(&root_file, serde_json::to_string_pretty(&root_tok).unwrap()).unwrap();

    let del_out = run_chough(
        root,
        &[
            "attest",
            "delegate",
            "--parent",
            root_file.to_str().unwrap(),
            "--key",
            orch_key.to_str().unwrap(),
            "--subject",
            &worker_addr,
            "--action",
            "write",
            "--path",
            "src/attest.rs",
            "--ttl",
            "1800",
            "--now",
            now,
        ],
    );
    assert!(del_out.status.success());
    let del_tok = json_stdout(&del_out);
    assert_eq!(del_tok["payload"]["version"], "corvid-cap/v2");
    assert_eq!(del_tok["signatures"].as_array().unwrap().len(), 2);

    let chain_file = root.join("chain-v2.json");
    std::fs::write(
        &chain_file,
        serde_json::to_string_pretty(&vec![root_tok.clone(), del_tok.clone()]).unwrap(),
    )
    .unwrap();

    // Hybrid policy passes cleanly
    let ver_hybrid = run_chough(
        root,
        &[
            "attest",
            "verify-chain",
            "--chain",
            chain_file.to_str().unwrap(),
            "--trusted-human",
            &leif_addr,
            "--policy",
            "hybrid",
            "--repo",
            "CorvidLabs/chough",
            "--action",
            "write",
            "--path",
            "src/attest.rs",
            "--now",
            now,
        ],
    );
    assert!(
        ver_hybrid.status.success(),
        "hybrid verify failed: {}",
        String::from_utf8_lossy(&ver_hybrid.stderr)
    );
    let ver_json = json_stdout(&ver_hybrid);
    assert_eq!(ver_json["ok"], true);
    assert_eq!(ver_json["pq_verified"], true);

    // Anchor note is 85-byte corvid-attest/v2:h1:<sha256>
    let anchor = json_stdout(&run_chough(
        root,
        &[
            "attest",
            "anchor-note",
            "--chain",
            chain_file.to_str().unwrap(),
        ],
    ));
    let note = anchor["note"].as_str().unwrap();
    assert!(note.starts_with("corvid-attest/v2:h1:"), "got {note}");
    assert_eq!(note.len(), 84);

    // Tamper ONLY the ML-DSA-65 signature while keeping Ed25519 intact -> MUST fail even under classical policy!
    let mut tampered_del = del_tok.clone();
    let orig_pq_sig = tampered_del["signatures"][1]["sig"]
        .as_str()
        .unwrap()
        .to_string();
    let flipped = if let Some(rest) = orig_pq_sig.strip_prefix('A') {
        format!("B{rest}")
    } else {
        format!("A{}", &orig_pq_sig[1..])
    };
    tampered_del["signatures"][1]["sig"] = Value::String(flipped);
    let tampered_chain = root.join("tampered-pq.json");
    std::fs::write(
        &tampered_chain,
        serde_json::to_string_pretty(&vec![root_tok.clone(), tampered_del]).unwrap(),
    )
    .unwrap();
    let res_tampered = run_chough(
        root,
        &[
            "attest",
            "verify-chain",
            "--chain",
            tampered_chain.to_str().unwrap(),
            "--trusted-human",
            &leif_addr,
            "--now",
            now,
        ],
    );
    assert!(
        !res_tampered.status.success(),
        "tampered ML-DSA-65 sig MUST fail"
    );

    // Classical-only chain MUST fail under --policy hybrid (downgrade protection)
    let classic_root = json_stdout(&run_chough(
        root,
        &[
            "attest",
            "approve",
            "--key",
            classic_key.to_str().unwrap(),
            "--subject",
            &orch_addr,
            "--repo",
            "CorvidLabs/chough",
            "--quest",
            "pq-v2",
            "--action",
            "write",
            "--path",
            "src/**",
            "--intent",
            "classical",
            "--now",
            now,
        ],
    ));
    let classic_chain = root.join("classic-chain.json");
    std::fs::write(
        &classic_chain,
        serde_json::to_string_pretty(&vec![classic_root]).unwrap(),
    )
    .unwrap();
    let res_downgrade = run_chough(
        root,
        &[
            "attest",
            "verify-chain",
            "--chain",
            classic_chain.to_str().unwrap(),
            "--trusted-human",
            &classic_addr,
            "--policy",
            "hybrid",
            "--now",
            now,
        ],
    );
    assert!(
        !res_downgrade.status.success(),
        "classical chain MUST fail --policy hybrid"
    );

    // Repo revocation file .chough/trust/revocations.json auto-blocks revoked address
    std::fs::create_dir_all(root.join(".chough/trust")).unwrap();
    std::fs::write(
        root.join(".chough/trust/revocations.json"),
        serde_json::to_string(&serde_json::json!({ "revoked": [orch_addr] })).unwrap(),
    )
    .unwrap();
    let res_revoked = run_chough(
        root,
        &[
            "attest",
            "verify-chain",
            "--chain",
            chain_file.to_str().unwrap(),
            "--trusted-human",
            &leif_addr,
            "--policy",
            "hybrid",
            "--now",
            now,
        ],
    );
    assert!(
        !res_revoked.status.success(),
        "repo revocations.json MUST block revoked orch"
    );

    // Detached --prepare + attach-sig flow (rejects invalid sig, accepts valid sig)
    let prep = run_chough(
        root,
        &[
            "attest",
            "approve",
            "--prepare",
            "--issuer",
            &leif_addr,
            "--subject",
            &worker_addr,
            "--repo",
            "CorvidLabs/chough",
            "--quest",
            "detached",
            "--action",
            "read",
            "--path",
            "docs/**",
            "--intent",
            "Hardware wallet sign",
            "--now",
            now,
        ],
    );
    assert!(prep.status.success());
    let prep_json = json_stdout(&prep);
    assert!(prep_json["signable_sha256"].as_str().unwrap().len() == 64);
    let prep_file = root.join("prepared.json");
    std::fs::write(
        &prep_file,
        serde_json::to_string_pretty(&prep_json).unwrap(),
    )
    .unwrap();

    // Attaching garbage sig MUST be refused
    let bad_attach = run_chough(
        root,
        &[
            "attest",
            "attach-sig",
            "--token",
            prep_file.to_str().unwrap(),
            "--alg",
            "ed25519",
            "--sig",
            "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
        ],
    );
    assert!(
        !bad_attach.status.success(),
        "invalid detached sig MUST be refused"
    );

    // Attack: Substituting an attacker-controlled ML-DSA-65 pubkey/sig onto a hybrid token
    // MUST fail because entry.pubkey does not match the signed payload["issuer_key_id"].
    let _ = std::fs::remove_file(root.join(".chough/trust/revocations.json"));
    let mut sub_tok = root_tok.clone();
    sub_tok["signatures"][1] = del_tok["signatures"][1].clone();
    let sub_chain = root.join("substituted-pq.json");
    std::fs::write(
        &sub_chain,
        serde_json::to_string_pretty(&vec![sub_tok]).unwrap(),
    )
    .unwrap();
    let res_sub = run_chough(
        root,
        &[
            "attest",
            "verify-chain",
            "--chain",
            sub_chain.to_str().unwrap(),
            "--trusted-human",
            &leif_addr,
            "--policy",
            "hybrid",
            "--now",
            now,
        ],
    );
    assert!(
        !res_sub.status.success(),
        "substituted ML-DSA-65 pubkey MUST fail issuer_key_id binding"
    );
    assert!(
        String::from_utf8_lossy(&res_sub.stderr).contains("issuer_key_id"),
        "expected issuer_key_id mismatch error, got: {}",
        String::from_utf8_lossy(&res_sub.stderr)
    );

    // Attack: Classical-only corvid-cap/v2 token (no issuer_key_id) with an appended ml-dsa-65
    // entry MUST fail --policy hybrid (blocks hybrid bypass).
    let mut v2_classic = json_stdout(&run_chough(
        root,
        &[
            "attest",
            "approve",
            "--key",
            classic_key.to_str().unwrap(),
            "--v2",
            "--subject",
            &orch_addr,
            "--repo",
            "CorvidLabs/chough",
            "--quest",
            "pq-v2",
            "--action",
            "write",
            "--path",
            "src/**",
            "--intent",
            "v2-classical",
            "--now",
            now,
        ],
    ));
    v2_classic["signatures"]
        .as_array_mut()
        .unwrap()
        .push(del_tok["signatures"][1].clone());
    let bypass_chain = root.join("bypass-pq.json");
    std::fs::write(
        &bypass_chain,
        serde_json::to_string_pretty(&vec![v2_classic]).unwrap(),
    )
    .unwrap();
    let res_bypass = run_chough(
        root,
        &[
            "attest",
            "verify-chain",
            "--chain",
            bypass_chain.to_str().unwrap(),
            "--trusted-human",
            &classic_addr,
            "--policy",
            "hybrid",
            "--now",
            now,
        ],
    );
    assert!(
        !res_bypass.status.success(),
        "appended attacker ML-DSA-65 entry on classical v2 token MUST fail"
    );
    assert!(
        String::from_utf8_lossy(&res_bypass.stderr).contains("issuer_key_id"),
        "expected issuer_key_id requirement error, got: {}",
        String::from_utf8_lossy(&res_bypass.stderr)
    );
}

/// REQ-cli-091 (#568), TC-cli-attest-key-guards: `keygen` never overwrites a key file and
/// never writes one inside a Git worktree, where one `git add` would commit the seed.
#[test]
fn keygen_refuses_an_existing_key_and_a_path_inside_a_repository() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let key = root.join("human.key");
    keygen(root, &key, "human");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&key).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600, "the key file is readable only by its owner");
    }
    let before = std::fs::read(&key).unwrap();
    let again = run_chough(root, &["attest", "keygen", "--key", key.to_str().unwrap()]);
    let said = String::from_utf8_lossy(&again.stderr);
    assert!(
        !again.status.success() && said.contains("refused:key-exists"),
        "{said}"
    );
    assert_eq!(std::fs::read(&key).unwrap(), before, "the key is unchanged");

    let repo = root.join("repo");
    std::fs::create_dir(&repo).unwrap();
    let init = Command::new("git")
        .arg("-C")
        .arg(&repo)
        .args(["init", "-q"])
        .output()
        .unwrap();
    assert!(init.status.success());
    for inside in [repo.join("signer.key"), repo.join("keys/new/signer.key")] {
        let refused = run_chough(
            root,
            &["attest", "keygen", "--key", inside.to_str().unwrap()],
        );
        let said = String::from_utf8_lossy(&refused.stderr);
        assert!(
            !refused.status.success() && said.contains("refused:key-in-repository"),
            "{}: {said}",
            inside.display()
        );
        assert!(
            !inside.exists(),
            "no key was written at {}",
            inside.display()
        );
    }
    assert!(!repo.join("keys").exists(), "no directory was created");
}

/// REQ-records-006 (#568), TC-records-key-seed-leak: a `chough attest` key seed is a
/// private key, so a record never carries one.
#[cfg(unix)]
#[test]
fn a_key_seed_is_refused_as_a_leak_and_redacted_under_redact() {
    let fixture = common::Fixture::new();
    fixture.init();
    let seed = "\"seed_hex\": \"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\"";
    let note = format!("SYNTHETIC: key file holds {seed}");
    let refused = fixture.fails(&["checkpoint", "--next-action", &note]);
    assert!(
        refused.contains("refused:leak") && refused.contains("private-key"),
        "{refused}"
    );
    assert!(
        !refused.contains("0123456789abcdef"),
        "the refusal never shows the seed"
    );
    fixture.ok(&["checkpoint", "--redact", "--next-action", &note]);
    let kept = fixture.checkpoint()["next_action"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(
        kept.contains("<redacted:private-key>") && !kept.contains("0123456789abcdef"),
        "{kept}"
    );
}

/// REQ-cli-092 (#570): `--encrypt` stores private seeds encrypted with Argon2id +
/// ChaCha20-Poly1305 (no plaintext `seed_hex` or `pq_seed_hex` on disk), refuses wrong
/// passphrases, and supports both Ed25519 and hybrid `ed25519+ml-dsa-65` keys.
#[test]
fn encrypted_keys_hide_seeds_at_rest_and_verify_with_correct_passphrase() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let enc_key = root.join("human-enc.json");
    let orch_key = root.join("orch.json");
    let orch_addr = keygen(root, &orch_key, "agent:orch");

    let keygen_out = Command::new(env!("CARGO_BIN_EXE_chough"))
        .current_dir(root)
        .env("CHOUGH_KEY_PASSPHRASE", "correct-horse-battery-staple")
        .args([
            "attest",
            "keygen",
            "--key",
            enc_key.to_str().unwrap(),
            "--label",
            "human:encrypted",
            "--alg",
            "ed25519+ml-dsa-65",
            "--encrypt",
        ])
        .output()
        .unwrap();
    assert!(
        keygen_out.status.success(),
        "encrypted keygen failed: {}",
        String::from_utf8_lossy(&keygen_out.stderr)
    );
    let gen_json = json_stdout(&keygen_out);
    assert_eq!(gen_json["encrypted"], true);
    let human_addr = gen_json["address"].as_str().unwrap().to_string();

    // Confirm zero plaintext seed material on disk.
    let on_disk = std::fs::read_to_string(&enc_key).unwrap();
    assert!(
        !on_disk.contains("seed_hex") && !on_disk.contains("pq_seed_hex"),
        "encrypted key file must not contain plaintext seed fields: {on_disk}"
    );
    assert!(on_disk.contains("\"kdf\": \"argon2id\""));
    assert!(on_disk.contains("\"cipher\": \"chacha20-poly1305\""));

    // Wrong passphrase must fail with refused:key-decrypt-failed.
    let bad = Command::new(env!("CARGO_BIN_EXE_chough"))
        .current_dir(root)
        .env("CHOUGH_KEY_PASSPHRASE", "wrong-passphrase")
        .args([
            "attest",
            "approve",
            "--key",
            enc_key.to_str().unwrap(),
            "--subject",
            &orch_addr,
            "--repo",
            "CorvidLabs/chough",
            "--quest",
            "q-570",
            "--action",
            "read",
            "--path",
            "src/**",
            "--intent",
            "Test encrypted key",
        ])
        .output()
        .unwrap();
    assert!(!bad.status.success());
    assert!(
        String::from_utf8_lossy(&bad.stderr).contains("refused:key-decrypt-failed"),
        "expected decrypt refusal, got: {}",
        String::from_utf8_lossy(&bad.stderr)
    );

    // Correct passphrase signs a hybrid corvid-cap/v2 token that verifies under --policy hybrid.
    let ok = Command::new(env!("CARGO_BIN_EXE_chough"))
        .current_dir(root)
        .env("CHOUGH_KEY_PASSPHRASE", "correct-horse-battery-staple")
        .args([
            "attest",
            "approve",
            "--key",
            enc_key.to_str().unwrap(),
            "--subject",
            &orch_addr,
            "--repo",
            "CorvidLabs/chough",
            "--quest",
            "q-570",
            "--action",
            "read",
            "--path",
            "src/**",
            "--intent",
            "Test encrypted key",
            "--now",
            "1800000000",
        ])
        .output()
        .unwrap();
    assert!(
        ok.status.success(),
        "approve with encrypted key failed: {}",
        String::from_utf8_lossy(&ok.stderr)
    );
    let tok = json_stdout(&ok);
    let chain_path = root.join("chain-enc.json");
    std::fs::write(
        &chain_path,
        serde_json::to_string_pretty(&serde_json::json!([tok])).unwrap(),
    )
    .unwrap();
    let verify = run_chough(
        root,
        &[
            "attest",
            "verify-chain",
            "--chain",
            chain_path.to_str().unwrap(),
            "--trusted-human",
            &human_addr,
            "--policy",
            "hybrid",
            "--repo",
            "CorvidLabs/chough",
            "--action",
            "read",
            "--path",
            "src/attest.rs",
            "--now",
            "1800000100",
        ],
    );
    assert!(
        verify.status.success(),
        "verify-chain on encrypted hybrid key failed: {}",
        String::from_utf8_lossy(&verify.stderr)
    );

    // Encrypted classical Ed25519 key keeps version `corvid-key/v1` with `encryption` block.
    let enc_ed_key = root.join("human-enc-ed.json");
    let gen_ed = Command::new(env!("CARGO_BIN_EXE_chough"))
        .current_dir(root)
        .env("CHOUGH_KEY_PASSPHRASE", "ed-passphrase")
        .args([
            "attest",
            "keygen",
            "--key",
            enc_ed_key.to_str().unwrap(),
            "--alg",
            "ed25519",
            "--encrypt",
        ])
        .output()
        .unwrap();
    assert!(gen_ed.status.success());
    assert_eq!(json_stdout(&gen_ed)["version"], "corvid-key/v1");

    // Mixing plaintext seed_hex with encryption block is refused.
    let mut mixed: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&enc_key).unwrap()).unwrap();
    mixed["seed_hex"] = serde_json::json!("00".repeat(32));
    let mixed_path = root.join("mixed.json");
    std::fs::write(&mixed_path, serde_json::to_string_pretty(&mixed).unwrap()).unwrap();
    let res_mixed = Command::new(env!("CARGO_BIN_EXE_chough"))
        .current_dir(root)
        .env("CHOUGH_KEY_PASSPHRASE", "correct-horse-battery-staple")
        .args([
            "attest",
            "approve",
            "--key",
            mixed_path.to_str().unwrap(),
            "--subject",
            &orch_addr,
            "--repo",
            "CorvidLabs/chough",
            "--quest",
            "q-570",
            "--action",
            "read",
            "--path",
            "src/**",
            "--intent",
            "Should refuse mixed key",
        ])
        .output()
        .unwrap();
    assert!(!res_mixed.status.success());
    assert!(
        String::from_utf8_lossy(&res_mixed.stderr).contains("refused:key-malformed"),
        "expected refused:key-malformed, got: {}",
        String::from_utf8_lossy(&res_mixed.stderr)
    );

    // Stripping encryption from a hybrid corvid-key/v2 and pasting a classical seed_hex is refused.
    let mut downgraded: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&enc_key).unwrap()).unwrap();
    downgraded.as_object_mut().unwrap().remove("encryption");
    downgraded["seed_hex"] = serde_json::json!("11".repeat(32));
    let down_path = root.join("downgraded.json");
    std::fs::write(
        &down_path,
        serde_json::to_string_pretty(&downgraded).unwrap(),
    )
    .unwrap();
    let res_down = run_chough(
        root,
        &[
            "attest",
            "approve",
            "--key",
            down_path.to_str().unwrap(),
            "--subject",
            &orch_addr,
            "--repo",
            "CorvidLabs/chough",
            "--quest",
            "q-570",
            "--action",
            "read",
            "--path",
            "src/**",
            "--intent",
            "Should refuse downgrade",
        ],
    );
    assert!(!res_down.status.success());
    assert!(
        String::from_utf8_lossy(&res_down.stderr).contains("refused:key-downgrade"),
        "expected refused:key-downgrade, got: {}",
        String::from_utf8_lossy(&res_down.stderr)
    );
}

/// REQ-cli-092 (#570): `attach-sig --alg ed25519-mx` verifies Algorand `MX`-prefixed
/// external wallet signatures (Pera `signData`) and `verify-chain` accepts them.
#[test]
fn attach_sig_and_verify_chain_support_algorand_mx_wallet_signatures() {
    use ed25519_dalek::{Signer as _, SigningKey};

    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let wallet_key = root.join("sim-wallet.json");
    let orch_key = root.join("orch.json");
    let wallet_addr = keygen(root, &wallet_key, "human:pera");
    let orch_addr = keygen(root, &orch_key, "agent:orch");

    let prep = run_chough(
        root,
        &[
            "attest",
            "approve",
            "--prepare",
            "--issuer",
            &wallet_addr,
            "--subject",
            &orch_addr,
            "--repo",
            "CorvidLabs/chough",
            "--quest",
            "q-mx",
            "--action",
            "read",
            "--path",
            "src/**",
            "--intent",
            "Sign from Pera wallet",
            "--now",
            "1800000000",
        ],
    );
    assert!(prep.status.success());
    let prep_json = json_stdout(&prep);
    let prep_path = root.join("prep.json");
    std::fs::write(
        &prep_path,
        serde_json::to_string_pretty(&prep_json).unwrap(),
    )
    .unwrap();

    // Simulate Pera signData: Ed25519 sign over b"MX" || signable_bytes
    let kf: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&wallet_key).unwrap()).unwrap();
    let seed_hex = kf["seed_hex"].as_str().unwrap();
    let mut seed = [0u8; 32];
    for (i, chunk) in seed_hex.as_bytes().chunks(2).enumerate() {
        seed[i] = u8::from_str_radix(std::str::from_utf8(chunk).unwrap(), 16).unwrap();
    }
    let sk = SigningKey::from_bytes(&seed);
    let signable_b64 = prep_json["signable_b64"].as_str().unwrap();
    let signable_bytes = decode_base64url_test(signable_b64);
    let mut mx_msg = Vec::with_capacity(2 + signable_bytes.len());
    mx_msg.extend_from_slice(b"MX");
    mx_msg.extend_from_slice(&signable_bytes);
    let sig_b64 = encode_base64url_test(&sk.sign(&mx_msg).to_bytes());

    let attached = run_chough(
        root,
        &[
            "attest",
            "attach-sig",
            "--token",
            prep_path.to_str().unwrap(),
            "--alg",
            "ed25519-mx",
            "--sig",
            &sig_b64,
        ],
    );
    assert!(
        attached.status.success(),
        "attach-sig ed25519-mx failed: {}",
        String::from_utf8_lossy(&attached.stderr)
    );
    let signed_tok = json_stdout(&attached);
    let chain_path = root.join("chain-mx.json");
    std::fs::write(
        &chain_path,
        serde_json::to_string_pretty(&serde_json::json!([signed_tok])).unwrap(),
    )
    .unwrap();

    let verify = run_chough(
        root,
        &[
            "attest",
            "verify-chain",
            "--chain",
            chain_path.to_str().unwrap(),
            "--trusted-human",
            &wallet_addr,
            "--repo",
            "CorvidLabs/chough",
            "--action",
            "read",
            "--path",
            "src/attest.rs",
            "--now",
            "1800000100",
        ],
    );
    assert!(
        verify.status.success(),
        "verify-chain on ed25519-mx failed: {}",
        String::from_utf8_lossy(&verify.stderr)
    );
}

fn encode_base64url_test(input: &[u8]) -> String {
    const ALPHA: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(ALPHA[((triple >> 18) & 0x3f) as usize] as char);
        out.push(ALPHA[((triple >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(ALPHA[((triple >> 6) & 0x3f) as usize] as char);
        }
        if chunk.len() > 2 {
            out.push(ALPHA[(triple & 0x3f) as usize] as char);
        }
    }
    out
}

fn decode_base64url_test(input: &str) -> Vec<u8> {
    let mut buf: u32 = 0;
    let mut bits: u8 = 0;
    let mut out = Vec::new();
    for b in input.bytes() {
        let v: u32 = match b {
            b'A'..=b'Z' => (b - b'A') as u32,
            b'a'..=b'z' => (b - b'a' + 26) as u32,
            b'0'..=b'9' => (b - b'0' + 52) as u32,
            b'-' => 62,
            b'_' => 63,
            b'=' => continue,
            _ => panic!("bad base64url byte"),
        };
        buf = (buf << 6) | v;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push(((buf >> bits) & 0xff) as u8);
        }
    }
    out
}
