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
