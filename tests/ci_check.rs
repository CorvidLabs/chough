use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};
use tempfile::TempDir;

struct Repo {
    dir: TempDir,
}

impl Repo {
    fn new() -> Self {
        let dir = TempDir::new().expect("create temp dir");
        let repo = Self { dir };
        repo.git(&["init", "-b", "main"]);
        repo.git(&["config", "user.name", "Test User"]);
        repo.git(&["config", "user.email", "test@example.com"]);
        repo.git(&["config", "commit.gpgsign", "false"]);

        // Baseline repository with code, SpecSync, and HI criteria.
        repo.write("src/lib.rs", "pub fn answer() -> u32 { 42 }\n");
        repo.write("README.md", "# Example repo\n");
        repo.write("INTENT.md", "# Intent\n\n- [flow](hi/flow.md)\n");
        repo.write(
            "hi/flow.md",
            "---\nhi: 1\nfamilies: [FLOW, ASSET]\n---\n\n## Criteria\n\n- **FLOW-16**  Recorded decisions stay honest.\n- **ASSET-15.a**  Assets track provenance.\n",
        );
        repo.write(".specsync/config.toml", "version = 2\n");
        repo.commit("initial commit");

        // Create a feature branch off main.
        repo.git(&["checkout", "-b", "feat/work"]);
        repo
    }

    fn root(&self) -> &Path {
        self.dir.path()
    }

    fn write(&self, rel: &str, content: &str) {
        let path = self.root().join(rel);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create parent dirs");
        }
        fs::write(&path, content).expect("write file");
    }

    fn git(&self, args: &[&str]) {
        let output = Command::new("git")
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .arg("-C")
            .arg(self.root())
            .args(args)
            .output()
            .expect("run git");
        assert!(
            output.status.success(),
            "git {:?} failed:\nstdout: {}\nstderr: {}",
            args,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn commit(&self, message: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-m", message]);
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_chough"))
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .arg("--root")
            .arg(self.root())
            .args(args)
            .output()
            .expect("run chough")
    }

    fn run_json(&self, args: &[&str]) -> (bool, Value) {
        let mut full = args.to_vec();
        full.push("--json");
        let output = self.run(&full);
        let stdout = String::from_utf8_lossy(&output.stdout);
        let value: Value = serde_json::from_str(&stdout).unwrap_or_else(|err| {
            panic!(
                "invalid JSON from {:?}: {err}\nstdout: {stdout}\nstderr: {}",
                full,
                String::from_utf8_lossy(&output.stderr)
            )
        });
        (output.status.success(), value)
    }
}

#[test]
fn code_only_pr_without_process_records_fails_and_names_missing() {
    let repo = Repo::new();
    repo.write("src/lib.rs", "pub fn answer() -> u32 { 43 }\n");
    repo.commit("change code without process records");

    let output = repo.run(&["ci", "check", "--base", "main"]);
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("FAIL"), "stdout: {stdout}");
    assert!(stdout.contains("Chough session"), "stdout: {stdout}");
    assert!(stdout.contains("SpecSync change"), "stdout: {stdout}");
    assert!(stdout.contains("HI criterion ID"), "stdout: {stdout}");

    let (ok, json) = repo.run_json(&["ci", "check", "--base", "main"]);
    assert!(!ok);
    assert_eq!(json["passed"], false);
    assert_eq!(json["mode"], "failed");
    assert_eq!(json["base"], "main");
    assert_eq!(json["touched_code"], serde_json::json!(["src/lib.rs"]));
    assert_eq!(json["sessions"], serde_json::json!([]));
    assert_eq!(json["changes"], serde_json::json!([]));
    assert_eq!(json["hi_ids"], serde_json::json!([]));
    assert_eq!(json["missing"].as_array().unwrap().len(), 3);
    assert!(json["waiver"].is_null());
}

#[test]
fn docs_only_pr_passes_with_docs_only_mode() {
    let repo = Repo::new();
    repo.write("README.md", "# Updated README\n");
    repo.write("docs/guide.md", "# Guide\n");
    repo.write("knowledge/note.txt", "note\n");
    repo.write("changelog.d/2026-12-18-docs.md", "- docs update\n");
    repo.commit("docs only update");

    // Auto-detects `main` without --base.
    let (ok, json) = repo.run_json(&["ci", "check"]);
    assert!(ok, "expected docs-only PR to pass: {json}");
    assert_eq!(json["passed"], true);
    assert_eq!(json["mode"], "docs-only");
    assert_eq!(json["base"], "main");
    assert_eq!(json["touched_code"], serde_json::json!([]));
    assert_eq!(json["missing"], serde_json::json!([]));
    assert!(json["waiver"].is_null());
}

#[test]
fn active_session_change_and_hi_id_passes() {
    let repo = Repo::new();
    repo.write("src/lib.rs", "pub fn answer() -> u32 { 44 }\n");
    repo.write(
        ".chough/sessions/2026-12-18-feat-work/session.md",
        "---\nid: 2026-12-18-feat-work\ncriteria: [ASSET-15.a]\n---\n\n# Session\n",
    );
    repo.write(
        ".specsync/changes/feat-work/change.md",
        "# Feat work\n\nImplements ASSET-15.a.\n",
    );
    repo.commit("code with active session, change, and HI id");

    let (ok, json) = repo.run_json(&["ci", "check", "--base", "main"]);
    assert!(ok, "expected active records to pass: {json}");
    assert_eq!(json["passed"], true);
    assert_eq!(json["mode"], "verified");
    assert_eq!(json["touched_code"], serde_json::json!(["src/lib.rs"]));
    assert_eq!(
        json["sessions"],
        serde_json::json!([".chough/sessions/2026-12-18-feat-work/session.md"])
    );
    assert_eq!(
        json["changes"],
        serde_json::json!([".specsync/changes/feat-work"])
    );
    assert_eq!(json["hi_ids"], serde_json::json!(["ASSET-15.a"]));
    assert_eq!(json["missing"], serde_json::json!([]));
    assert!(json["waiver"].is_null());
}

#[test]
fn archived_session_and_archived_change_with_hi_id_passes() {
    let repo = Repo::new();
    repo.write("src/lib.rs", "pub fn answer() -> u32 { 45 }\n");
    repo.write(
        ".chough/archive/sessions/2026-12-18-feat-work.md",
        "---\nid: 2026-12-18-feat-work\n---\n\n# Archived story\n\nVerified FLOW-16.\n",
    );
    repo.write(
        ".specsync/archive/changes/2026-12-18-feat-work/change.md",
        "# Archived change\n",
    );
    repo.commit("code with archived session, archived change, and HI id");

    let (ok, json) = repo.run_json(&["ci", "check", "--base", "main"]);
    assert!(ok, "expected archived records to pass: {json}");
    assert_eq!(json["passed"], true);
    assert_eq!(json["mode"], "verified");
    assert_eq!(
        json["sessions"],
        serde_json::json!([".chough/archive/sessions/2026-12-18-feat-work.md"])
    );
    assert_eq!(
        json["changes"],
        serde_json::json!([".specsync/archive/changes/2026-12-18-feat-work"])
    );
    assert_eq!(json["hi_ids"], serde_json::json!(["FLOW-16"]));
    assert_eq!(json["missing"], serde_json::json!([]));
}

#[test]
fn nonexistent_hi_id_is_rejected() {
    let repo = Repo::new();
    repo.write("src/lib.rs", "pub fn answer() -> u32 { 46 }\n");
    repo.write(
        ".chough/sessions/2026-12-18-feat-work/session.md",
        "# Session\n\nCites BOGUS-999 which is not in hi/.\n",
    );
    repo.write(".specsync/changes/feat-work/change.md", "# Change\n");
    repo.commit("code with unknown HI id");

    let (ok, json) = repo.run_json(&["ci", "check", "--base", "main"]);
    assert!(!ok);
    assert_eq!(json["passed"], false);
    assert_eq!(json["mode"], "failed");
    assert_eq!(json["hi_ids"], serde_json::json!([]));
    assert_eq!(json["missing"].as_array().unwrap().len(), 1);
    assert!(
        json["missing"][0]
            .as_str()
            .unwrap()
            .contains("HI criterion ID")
    );
}

#[test]
fn waiver_passes_when_complete_and_fails_when_incomplete() {
    let repo = Repo::new();
    repo.write("src/lib.rs", "pub fn answer() -> u32 { 47 }\n");
    repo.commit("emergency hotfix");

    // Complete waiver passes and reports waiver details.
    let (ok, json) = repo.run_json(&[
        "ci",
        "check",
        "--base",
        "main",
        "--waived-by",
        "octocat",
        "--waiver-reason",
        "emergency CI hotfix approved via process-waiver label",
    ]);
    assert!(ok, "expected waiver to pass: {json}");
    assert_eq!(json["passed"], true);
    assert_eq!(json["mode"], "waived");
    assert_eq!(json["missing"], serde_json::json!([]));
    assert_eq!(json["waiver"]["by"], "octocat");
    assert_eq!(
        json["waiver"]["reason"],
        "emergency CI hotfix approved via process-waiver label"
    );

    // Text mode prints waiver path.
    let text_out = repo.run(&[
        "ci",
        "check",
        "--base",
        "main",
        "--waived-by",
        "octocat",
        "--waiver-reason",
        "hotfix",
    ]);
    assert!(text_out.status.success());
    let stdout = String::from_utf8_lossy(&text_out.stdout);
    assert!(stdout.contains("waived"), "stdout: {stdout}");
    assert!(stdout.contains("octocat"), "stdout: {stdout}");
    assert!(stdout.contains("hotfix"), "stdout: {stdout}");

    // Missing --waiver-reason fails.
    let missing_reason = repo.run(&["ci", "check", "--base", "main", "--waived-by", "octocat"]);
    assert_eq!(missing_reason.status.code(), Some(1));

    // Missing --waived-by fails.
    let missing_actor = repo.run(&["ci", "check", "--base", "main", "--waiver-reason", "hotfix"]);
    assert_eq!(missing_actor.status.code(), Some(1));

    // Blank actor or reason fails.
    let blank_reason = repo.run(&[
        "ci",
        "check",
        "--base",
        "main",
        "--waived-by",
        "octocat",
        "--waiver-reason",
        "   ",
    ]);
    assert_eq!(blank_reason.status.code(), Some(1));
}

#[test]
fn code_path_flag_and_policy_toml_control_code_classification() {
    let repo = Repo::new();
    repo.write("scripts/deploy.sh", "#!/bin/sh\necho hi\n");
    repo.commit("touch scripts only");

    // With --code-path src/, scripts/deploy.sh is not considered code -> docs-only pass.
    let (ok, json) = repo.run_json(&["ci", "check", "--base", "main", "--code-path", "src/"]);
    assert!(ok, "expected docs-only with --code-path src/: {json}");
    assert_eq!(json["mode"], "docs-only");

    // With --code-path scripts/, scripts/deploy.sh triggers the gate -> fail.
    let (ok, json) = repo.run_json(&["ci", "check", "--base", "main", "--code-path", "scripts/"]);
    assert!(!ok);
    assert_eq!(json["mode"], "failed");
    assert_eq!(
        json["touched_code"],
        serde_json::json!(["scripts/deploy.sh"])
    );

    // With .chough/policy.toml restricting code_paths to ["src/"], scripts/ is ignored.
    repo.write(".chough/policy.toml", "code_paths = [\"src/\"]\n");
    repo.commit("add policy.toml");
    let (ok, json) = repo.run_json(&["ci", "check", "--base", "main"]);
    assert!(ok, "expected policy.toml to exclude scripts/: {json}");
    assert_eq!(json["mode"], "docs-only");
}
