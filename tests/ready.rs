//! REQ-cli-067 (DRIVE-29): `chough change ready` lists everything still missing
//! and names the command that fixes each piece. Unix only: the stand-in is a shell script.
#![cfg(unix)]

mod common;

use common::Fixture;
use sha2::{Digest, Sha256};
use std::process::Command;

const ID: &str = "demo";
const STUB: &str = r#"#!/bin/sh
set -eu
# SpecSync 6.4.0's approval dry run (#406): the change's dry-run.json when it has one,
# exiting 1 when it refuses; otherwise an accepting document. READY_TEST_DRY_RUN=none
# plays a SpecSync without the dry run.
if [ "${1:-}" = --json ] && [ "${2:-}" = change ] && [ "${3:-}" = approve ]; then
  if [ "${READY_TEST_DRY_RUN:-}" = none ]; then
    echo "error: unexpected argument '--dry-run' found" >&2
    exit 2
  fi
  if [ -f ".specsync/changes/$4/dry-run.json" ]; then
    cat ".specsync/changes/$4/dry-run.json"
    if grep -q '"would_approve":false' ".specsync/changes/$4/dry-run.json"; then
      exit 1
    fi
    exit 0
  fi
  printf '{"id":"%s","dry_run":true,"would_approve":true,"checks":[]}\n' "$4"
  exit 0
fi
if [ "${1:-}" = change ] && [ "${2:-}" = show ]; then
  cat ".specsync/changes/$3/show.json"
  exit 0
fi
if [ "${1:-}" = check ]; then
  # Whether a hash file was there when the check started (#404).
  if [ -n "${READY_TEST_SEEN:-}" ]; then
    if [ -e .specsync/hashes.json ]; then echo present; else echo absent; fi >>"$READY_TEST_SEEN"
  fi
  name=$(ls -1 .specsync/changes | head -n 1)
  cat ".specsync/changes/$name/check.json"
  exit 0
fi
printf '{}\n'
"#;
const OLD_DELTA: &str = "## MODIFIED\n\n### REQUIREMENT REQ-cli-001\n\nOld line.\n";
const OLD_REQ: &str = "### REQ-cli-001\n\nOld line.\n";
const NEW_DELTA: &str = "## MODIFIED\n\n### REQUIREMENT REQ-cli-001\n\nNew line.\n";
const NEW_REQ: &str = "### REQ-cli-001\n\nNew line.\n";

fn project(requirements: &str, paths: &[&str]) -> Fixture {
    let fixture = Fixture::new();
    fixture.write("specs/cli/requirements.md", requirements);
    fixture.write("bin/specsync", STUB);
    fixture.executable("bin/specsync");
    fixture.write(
        ".specsync/sdd.json",
        "{\"verification_ignored_paths\":[\".chough/archive/\",\".chough/bugs/\",\".chough/sessions/\"]}\n",
    );
    fixture.write(".specsync/hashes.json", "original\n");
    fixture.commit("base");
    let base = head(&fixture);
    write_change(&fixture, &base, "draft", paths, false);
    fixture
}

fn write_change(fixture: &Fixture, base: &str, state: &str, paths: &[&str], no_spec: bool) {
    let specs = if no_spec { "[]" } else { "[\"cli\"]" };
    let paths = serde_json::to_string(paths).unwrap();
    let no_spec = if no_spec { "true" } else { "false" };
    fixture.write(
        &format!(".specsync/changes/{ID}/state.json"),
        &format!(
            "{{\"state\":\"{state}\",\"base_commit\":\"{base}\",\"affected_specs\":{specs},\"affected_paths\":{paths},\"no_spec_change\":{no_spec},\"selected_artifacts\":[\"context\"]}}\n"
        ),
    );
    fixture.write(
        &format!(".specsync/changes/{ID}/show.json"),
        "{\"questions\":[]}\n",
    );
    fixture.write(
        &format!(".specsync/changes/{ID}/check.json"),
        "{\"warnings\":[]}\n",
    );
    fixture.write(
        &format!(".specsync/changes/{ID}/deltas/cli.md"),
        "## ADDED\n\n### REQUIREMENT REQ-cli-067\n\nReadiness.\n",
    );
    fixture.write(
        &format!(".specsync/changes/{ID}/context.md"),
        "The change adds a readiness report.\n",
    );
}

fn head(fixture: &Fixture) -> String {
    let output = Command::new("git")
        .current_dir(fixture.root())
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap().trim().to_string()
}

fn porcelain(fixture: &Fixture) -> String {
    let output = Command::new("git")
        .current_dir(fixture.root())
        .args(["status", "--porcelain"])
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

fn report(findings: &[(&str, &str)]) -> String {
    let mut out = format!("chough change ready {ID}\n\n");
    if findings.is_empty() {
        out.push_str("Nothing is missing.\n");
        return out;
    }
    for (text, fix) in findings {
        out.push_str(&format!("- {text}\n  Fix: `{fix}`\n"));
    }
    out.push('\n');
    let noun = if findings.len() == 1 {
        "finding"
    } else {
        "findings"
    };
    out.push_str(&format!("{} {noun}.\n", findings.len()));
    out
}

fn assert_report(fixture: &Fixture, findings: &[(&str, &str)]) {
    let before = porcelain(fixture);
    let hashes = fixture.read(".specsync/hashes.json");
    let output = fixture.run(&["change", "ready", ID]);
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(stdout, report(findings), "stderr:\n{stderr}");
    assert!(stderr.is_empty(), "{stderr}");
    let code = if findings.is_empty() { 0 } else { 1 };
    assert_eq!(output.status.code(), Some(code));
    assert_eq!(fixture.read(".specsync/hashes.json"), hashes);
    assert_eq!(porcelain(fixture), before);
}

fn frame(tag: &[u8], value: &[u8], hasher: &mut Sha256) {
    hasher.update((tag.len() as u64).to_be_bytes());
    hasher.update(tag);
    hasher.update((value.len() as u64).to_be_bytes());
    hasher.update(value);
}

fn framed(domain: &[u8], fields: &[(&[u8], &[u8])]) -> String {
    let mut hasher = Sha256::new();
    frame(b"domain", domain, &mut hasher);
    for (tag, value) in fields {
        frame(tag, value, &mut hasher);
    }
    format!("{:x}", hasher.finalize())
}

fn delta_digest(body: &str) -> String {
    framed(
        b"specsync.approved-delta.v1",
        &[(b"module", b"cli"), (b"body", body.as_bytes())],
    )
}

fn base_digest(requirements: &str) -> String {
    let block = requirements.trim_matches(['\n', ' ', '\t']);
    framed(
        b"specsync.approved-delta-base.v1",
        &[
            (b"key", b"cli: REQUIREMENT REQ-cli-001"),
            (b"block", block.as_bytes()),
        ],
    )
}

fn approve(fixture: &Fixture, delta: &str, requirements: &str) {
    let body = delta_digest(delta);
    let base = base_digest(requirements);
    fixture.write(
        &format!(".specsync/changes/{ID}/approvals.json"),
        &format!(
            "{{\"approvals\":[{{\"gate\":\"definition\",\"approved_delta_digests\":{{\"cli\":\"{body}\"}},\"approved_delta_bases\":{{\"cli: REQUIREMENT REQ-cli-001\":\"{base}\"}}}}]}}\n"
        ),
    );
}

#[test]
fn a_draft_names_each_missing_fix_and_passes_once_they_are_fixed() {
    let fixture = project(OLD_REQ, &["src/"]);
    std::fs::remove_file(
        fixture
            .root()
            .join(format!(".specsync/changes/{ID}/deltas/cli.md")),
    )
    .unwrap();
    fixture.write(
        &format!(".specsync/changes/{ID}/deltas/notes.md"),
        "extra\n",
    );
    fixture.write(
        &format!(".specsync/changes/{ID}/show.json"),
        "{\"questions\":[{\"id\":\"acceptance_criteria\"}]}\n",
    );
    fixture.write(&format!(".specsync/changes/{ID}/context.md"), "TODO\n");
    // #404 (Q1 A): the missing and the extra delta come from SpecSync's dry run.
    let deltas =
        "semantic delta modules must exactly match affected specs (missing: cli; extra: notes)";
    fixture.write(
        &format!(".specsync/changes/{ID}/dry-run.json"),
        &refusing("deltas", deltas, None),
    );
    assert_report(
        &fixture,
        &[
            (
                "missing delta file .specsync/changes/demo/deltas/cli.md for affected spec cli",
                "create .specsync/changes/demo/deltas/cli.md with ## Added | ## Modified | ## Removed and ### REQUIREMENT <REQ-id> | ### SPEC SECTION <name>, then run chough change ready demo",
            ),
            (
                "unanswered question acceptance_criteria",
                "chough change answer demo acceptance_criteria \"<answer>\"",
            ),
            (
                &format!("the approval's deltas check refuses: {deltas}"),
                "chough change ready demo",
            ),
            (
                ".specsync/changes/demo/context.md is still a TODO placeholder",
                "complete .specsync/changes/demo/context.md",
            ),
        ],
    );
    std::fs::remove_file(
        fixture
            .root()
            .join(format!(".specsync/changes/{ID}/dry-run.json")),
    )
    .unwrap();
    fixture.write(
        &format!(".specsync/changes/{ID}/deltas/cli.md"),
        "## ADDED\n\n### REQUIREMENT REQ-cli-067\n\nReadiness.\n",
    );
    std::fs::remove_file(
        fixture
            .root()
            .join(format!(".specsync/changes/{ID}/deltas/notes.md")),
    )
    .unwrap();
    fixture.write(
        &format!(".specsync/changes/{ID}/show.json"),
        "{\"questions\":[]}\n",
    );
    fixture.write(
        &format!(".specsync/changes/{ID}/context.md"),
        "The change adds a readiness report.\n",
    );
    assert_report(&fixture, &[]);
}

#[test]
fn a_stale_delta_is_named_until_the_body_is_rewritten() {
    assert_eq!(
        delta_digest(OLD_DELTA),
        "26e8d49573f595e176975eb425d1e937808a08a86943633e66461a0d56cc9b07"
    );
    assert_eq!(
        base_digest(OLD_REQ),
        "1d58afd5faaa83ca253b19d8f3031eeb35e76ba2aa45c824f15fd062300aaf34"
    );
    let fixture = project(OLD_REQ, &["specs/cli/requirements.md"]);
    let base = head(&fixture);
    fixture.write(&format!(".specsync/changes/{ID}/deltas/cli.md"), OLD_DELTA);
    approve(&fixture, OLD_DELTA, OLD_REQ);
    fixture.write("specs/cli/requirements.md", NEW_REQ);
    // #444: the finding names both ways out — rebase the delta onto the current text
    // (a new approval), or restore the approved base text from the commit history still
    // holds, which keeps the approval the human already gave.
    assert_report(
        &fixture,
        &[(
            "stale canonical text for cli REQ-cli-001",
            &format!(
                "rewrite .specsync/changes/demo/deltas/cli.md and then chough change ready demo, or — when the canonical edit was never approved wording — restore the approved text: git checkout {base} -- specs/cli/requirements.md (then chough change ready demo again)"
            ),
        )],
    );
    fixture.write(&format!(".specsync/changes/{ID}/deltas/cli.md"), NEW_DELTA);
    assert_report(&fixture, &[]);
}

#[test]
fn a_delta_that_already_carries_the_canonical_move_is_not_named() {
    let committed = "### REQ-cli-001\n\nalpha\ntail\n";
    let current = "### REQ-cli-001\n\nalpha\ngamma\ntail\n";
    let delta = "## MODIFIED\n\n### REQUIREMENT REQ-cli-001\n\nalpha\ngamma\ntail\nbeta\n";
    let fixture = project(committed, &["specs/cli/requirements.md"]);
    fixture.write(&format!(".specsync/changes/{ID}/deltas/cli.md"), delta);
    approve(&fixture, delta, committed);
    fixture.write("specs/cli/requirements.md", current);
    assert_report(&fixture, &[]);
}

/// #444: the restore hint names a commit only when history still holds the approved
/// base text. When no commit in the look-back holds it, the finding keeps the single
/// rebase hint rather than naming a checkout that cannot restore the approval's text.
#[test]
fn a_stale_finding_without_the_base_in_history_names_only_the_rewrite() {
    // The approved base text (OLD_REQ) was never committed: the repo holds different
    // text, so recover_base finds no commit and the hint stays the rewrite alone.
    let fixture = project(
        "### REQ-cli-001\n\nUnrelated committed text.\n",
        &["specs/cli/requirements.md"],
    );
    fixture.write(&format!(".specsync/changes/{ID}/deltas/cli.md"), OLD_DELTA);
    approve(&fixture, OLD_DELTA, OLD_REQ);
    assert_report(
        &fixture,
        &[(
            "stale canonical text for cli REQ-cli-001",
            "rewrite .specsync/changes/demo/deltas/cli.md and then chough change ready demo",
        )],
    );
}

#[test]
fn an_undocumented_export_in_a_declared_file_is_named() {
    let fixture = project(OLD_REQ, &["src/lib.rs"]);
    fixture.write(
        &format!(".specsync/changes/{ID}/check.json"),
        "{\"errors\":[],\"passed\":true,\"specs_checked\":1,\"warnings\":[\"specs/cli/cli.spec.md: 1/3 exports documented\",\"specs/cli/cli.spec.md: Undocumented export 'hidden' from src/lib.rs\",\"specs/cli/cli.spec.md: Undocumented export 'other' from src/other.rs\"]}\n",
    );
    assert_report(
        &fixture,
        &[(
            "undocumented export 'hidden' from src/lib.rs",
            "document hidden in specs/cli/cli.spec.md",
        )],
    );
}

#[test]
fn a_case_that_links_another_modules_requirement_is_named() {
    let path = ".chough/cases/cli.cross.cases.toml";
    let fixture = project(OLD_REQ, &[path]);
    fixture.write(
        path,
        "profile = \"chough-testing/1\"\nmodule = \"cli\"\n\n[[case]]\nid = \"TC-own\"\nrequirements = [\"REQ-cli-001\"]\n\n[[case]]\nid = \"TC-cross\"\nrequirements = [\"REQ-records-002\", \"REQ-cli-002\"]\n",
    );
    assert_report(
        &fixture,
        &[(
            "TC-cross links REQ-records-002, owned by records",
            "move TC-cross to .chough/cases/records.cross.cases.toml",
        )],
    );
}

/// #483: a case in an underscore module folder (`specs/hash_cache/`, whose IDs SpecSync
/// may spell either way) is not reported as a cross-module link: `REQ-hash_cache-1`
/// resolves to the `hash_cache` folder through the same `specs/` lookup the evidence
/// links use (#397), so the case stays in its own module's file.
#[test]
fn a_case_in_an_underscore_module_folder_is_not_cross_module() {
    let fixture = Fixture::new();
    fixture.write("specs/cli/requirements.md", OLD_REQ);
    fixture.write(
        "specs/hash_cache/requirements.md",
        "### REQ-hash_cache-1\n\nCache each file's hash.\n",
    );
    fixture.write("bin/specsync", STUB);
    fixture.executable("bin/specsync");
    fixture.write(
        ".specsync/sdd.json",
        "{\"verification_ignored_paths\":[\".chough/archive/\",\".chough/bugs/\",\".chough/sessions/\"]}\n",
    );
    fixture.write(".specsync/hashes.json", "original\n");
    fixture.commit("base");
    let base = head(&fixture);
    let path = ".chough/cases/hash_cache.smoke.cases.toml";
    write_change(&fixture, &base, "draft", &[path], false);
    fixture.write(
        path,
        "profile = \"chough-testing/1\"\nmodule = \"hash_cache\"\n\n[[case]]\nid = \"TC-hash-cache-1\"\nrequirements = [\"REQ-hash_cache-1\"]\n",
    );
    assert_report(&fixture, &[]);
}

/// Regression: when a case links `REQ-<module>-<n>` whose module has no folder under
/// `specs/`, `requirement_owner` falls back to the parsed raw module name so the
/// cross-module mismatch is still flagged instead of silently skipped.
#[test]
fn a_case_linking_a_nonexistent_modules_requirement_is_still_flagged() {
    let path = ".chough/cases/cli.missing.cases.toml";
    let fixture = project(OLD_REQ, &[path]);
    fixture.write(
        path,
        "profile = \"chough-testing/1\"\nmodule = \"cli\"\n\n[[case]]\nid = \"TC-missing\"\nrequirements = [\"REQ-nonexistent-1\"]\n",
    );
    assert_report(
        &fixture,
        &[(
            "TC-missing links REQ-nonexistent-1, owned by nonexistent",
            "move TC-missing to .chough/cases/nonexistent.missing.cases.toml",
        )],
    );
}

/// REQ-cli-ready-bootstrap-1 (dogfood runs 1-2, 2026-12-14): chough's own bootstrap
/// files — the skill bundle, chough records, the .specsync baseline, hi/ intent files,
/// INTENT.md, knowledge/ scaffolding, .gitattributes — are never the change's product
/// surface, so ready does not name them as outside the declared paths, tracked or not.
/// A genuinely undeclared product path still is.
#[test]
fn chough_owned_bootstrap_files_are_not_outside_the_declared_paths() {
    let fixture = project(OLD_REQ, &["src/"]);
    let base = head(&fixture);
    for path in [
        ".agents/skills/chough-workflow/SKILL.md",
        ".chough/README.md",
        ".chough/sessions/2026-12-14-s/session.md",
        ".chough/bugs/2026-12-14-a-bug.md",
        ".specsync/change.lock",
        ".specsync/workflow-v2-baseline.json",
        // SpecSync 6.4.x's init and change adopt baseline (live dogfood, 2026-12-17):
        // its own writes, never a first change's product surface.
        ".specsync/config.toml",
        ".specsync/sdd.json",
        ".specsync/version",
        ".specsync/bootstrap.json",
        ".specsync/adoption-report.json",
        ".specsync/.gitignore",
        ".specsync/archive/changes/old/summary.md",
        ".specsync/lifecycle/add-a-note.json",
        "hi/AGENTS.md",
        "hi/intent.md",
        "INTENT.md",
        "knowledge/index.md",
        ".gitattributes",
    ] {
        fixture.write(path, "bootstrap\n");
    }
    // The bootstrap set committed (the first change's records commit) — still exempt.
    fixture.git(&["add", "."]);
    fixture.git(&["commit", "-q", "-m", "bootstrap records"]);
    fixture.write(".chough/sessions/2026-12-14-s/turn-2.md", "more\n");
    write_change(&fixture, &base, "draft", &["src/"], false);
    assert_report(&fixture, &[]);

    // A genuinely undeclared product path is still named, and the fix line stays complete.
    // Near-miss boundary (review finding): prefix/exact splits must not over-exempt —
    // INTENT.md is exact, the rest are directory prefixes; near-miss names stay reported.
    fixture.write("notes.txt", "note\n");
    fixture.write("INTENT.md.bak", "near miss\n");
    fixture.write(".choughfoo/x.md", "near miss\n");
    write_change(&fixture, &base, "draft", &["src/"], false);
    assert_report(
        &fixture,
        &[
            (
                "changed file .choughfoo/x.md is outside the declared paths",
                "chough change answer demo affected_paths \"src/,.choughfoo/x.md,INTENT.md.bak,notes.txt\"",
            ),
            (
                "changed file INTENT.md.bak is outside the declared paths",
                "chough change answer demo affected_paths \"src/,.choughfoo/x.md,INTENT.md.bak,notes.txt\"",
            ),
            (
                "changed file notes.txt is outside the declared paths",
                "chough change answer demo affected_paths \"src/,.choughfoo/x.md,INTENT.md.bak,notes.txt\"",
            ),
        ],
    );
}

#[test]
fn a_changed_file_outside_the_declared_paths_is_named() {
    let fixture = project(OLD_REQ, &["src/"]);
    let base = head(&fixture);
    fixture.write("notes.txt", "note\n");
    fixture.write("src/owned.rs", "fn owned() {}\n");
    fixture.write(".chough/sessions/note.md", "session\n");
    write_change(&fixture, &base, "Draft", &["src/"], false);
    assert_report(
        &fixture,
        &[(
            "changed file notes.txt is outside the declared paths",
            "chough change answer demo affected_paths \"src/,notes.txt\"",
        )],
    );
    write_change(&fixture, &base, "approved", &["src/"], false);
    assert_report(
        &fixture,
        &[(
            "changed file notes.txt is outside the declared paths",
            "specsync change send-back demo --actor <name> --reason \"notes.txt\"",
        )],
    );
}

/// #442: the readable report names a relayed approval.
#[test]
fn a_relayed_approval_is_named_on_the_ready_report() {
    let fixture = project(OLD_REQ, &["src/lib.rs"]);
    fixture.write(
        &format!(".specsync/changes/{ID}/approvals.json"),
        "{\"approvals\":[{\"gate\":\"definition\",\"actor\":\"SYNTHETIC Human\",\"relayed_by\":{\"decided_by\":\"SYNTHETIC Human\",\"words\":\"yes\",\"where\":\"a test\",\"recorded_by\":\"agent-t1\"}}]}\n",
    );
    let output = fixture.run(&["change", "ready", ID]);
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(
        text.contains("Approved by SYNTHETIC Human, relayed by agent-t1"),
        "{text}"
    );
}

#[test]
fn an_unknown_change_names_status() {
    let fixture = Fixture::new();
    for id in ["missing", "../secret"] {
        let output = fixture.run(&["change", "ready", id]);
        assert_eq!(output.status.code(), Some(1));
        assert!(output.stdout.is_empty());
        let stderr = String::from_utf8(output.stderr).unwrap();
        // An id that is not a valid change id is not shown as typed.
        let named = if id == "missing" {
            format!("no change `{id}` to read")
        } else {
            "no change to read: that is not a valid change id".to_string()
        };
        assert_eq!(stderr, format!("{named}\nFix: `chough change status`\n"));
    }
}

#[test]
fn a_missing_specsync_names_the_install_command() {
    let fixture = project(OLD_REQ, &["src/"]);
    std::fs::remove_file(
        fixture
            .root()
            .join(format!(".specsync/changes/{ID}/deltas/cli.md")),
    )
    .unwrap();
    let before = porcelain(&fixture);
    let hashes = fixture.read(".specsync/hashes.json");
    let output = fixture.run_with_env(&["change", "ready", ID], &[("PATH", "/usr/bin:/bin")]);
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    // CLI-3 (REQ-cli-076): the delta file this fixture deleted is named
    // with its path and grammar even when specsync cannot report the missing module.
    assert_eq!(
        stdout,
        report(&[
            (
                "missing delta file .specsync/changes/demo/deltas/cli.md for affected spec cli",
                "create .specsync/changes/demo/deltas/cli.md with ## Added | ## Modified | ## Removed and ### REQUIREMENT <REQ-id> | ### SPEC SECTION <name>, then run chough change ready demo",
            ),
            (
                "specsync cannot be started, so the approval, interview questions and undocumented exports were not checked",
                "cargo install --locked specsync@6.6.0",
            ),
        ]),
        "stderr:\n{stderr}"
    );
    assert!(stderr.is_empty(), "{stderr}");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        stdout
            .matches("cargo install --locked specsync@6.6.0")
            .count(),
        1
    );
    assert!(!stdout.contains("unanswered"));
    assert_eq!(fixture.read(".specsync/hashes.json"), hashes);
    assert_eq!(porcelain(&fixture), before);
}

/// REQ-cli-067 (#363): after another branch is merged in, the files that merge brought
/// are not the change's own, so they are not named as outside the declared paths. A
/// file the change's own commit touches outside its paths still is, and so is one left
/// uncommitted.
#[test]
fn files_a_merge_brought_in_are_not_outside_the_declared_paths() {
    let fixture = project(OLD_REQ, &["src/"]);
    let base = head(&fixture);
    // The change's own work, committed.
    fixture.write("src/owned.rs", "fn owned() {}\n");
    fixture.commit("the change's own work");
    let work = head(&fixture);
    // Another branch, from the base, adds files of its own; the work branch merges it.
    fixture.git(&["checkout", "-q", "-b", "other", &base]);
    fixture.write("docs/from-main.md", "from main\n");
    fixture.write("notes-from-main.txt", "from main\n");
    fixture.commit("main moved on");
    fixture.git(&["checkout", "-q", "-"]);
    assert_eq!(head(&fixture), work);
    fixture.git(&["merge", "-q", "--no-ff", "--no-edit", "other"]);
    write_change(&fixture, &base, "draft", &["src/"], false);
    assert_report(&fixture, &[]);

    // The change's own file outside its paths is still named, committed or not.
    fixture.write("own-outside.txt", "own\n");
    fixture.git(&["add", "own-outside.txt"]);
    fixture.git(&["commit", "-q", "-m", "an own file outside the paths"]);
    fixture.write("uncommitted-outside.txt", "own\n");
    write_change(&fixture, &base, "draft", &["src/"], false);
    assert_report(
        &fixture,
        &[
            (
                "changed file own-outside.txt is outside the declared paths",
                "chough change answer demo affected_paths \"src/,own-outside.txt,uncommitted-outside.txt\"",
            ),
            (
                "changed file uncommitted-outside.txt is outside the declared paths",
                "chough change answer demo affected_paths \"src/,own-outside.txt,uncommitted-outside.txt\"",
            ),
        ],
    );
}

/// REQ-cli-067 (the review of #311): what a merge commit itself changes is the change's
/// own work. A file outside the declared paths that only the merge's resolution
/// changed is named, while the files the other branch brought in are not.
#[test]
fn a_file_changed_only_in_a_merge_resolution_is_named() {
    let fixture = project(OLD_REQ, &["src/"]);
    let base = head(&fixture);
    fixture.write("src/owned.rs", "fn owned() {}\n");
    fixture.commit("the change's own work");
    fixture.git(&["checkout", "-q", "-b", "other", &base]);
    fixture.write("docs/from-main.md", "from main\n");
    fixture.write("shared.txt", "from main\n");
    fixture.commit("main moved on");
    fixture.git(&["checkout", "-q", "-"]);
    fixture.git(&["merge", "-q", "--no-ff", "--no-commit", "other"]);
    // The resolution edits a file the other branch brought, and adds one of its own.
    fixture.write("shared.txt", "changed while merging\n");
    fixture.write("added-while-merging.txt", "own\n");
    fixture.git(&["add", "shared.txt", "added-while-merging.txt"]);
    fixture.git(&["commit", "-q", "-m", "merge other, with edits"]);
    write_change(&fixture, &base, "draft", &["src/"], false);
    let fix =
        "chough change answer demo affected_paths \"src/,added-while-merging.txt,shared.txt\"";
    assert_report(
        &fixture,
        &[
            (
                "changed file added-while-merging.txt is outside the declared paths",
                fix,
            ),
            ("changed file shared.txt is outside the declared paths", fix),
        ],
    );
}

/// REQ-cli-093 (#584): a merge resolution's own file is named in a subdirectory too.
#[test]
fn a_merge_resolution_is_named_in_a_subdirectory() {
    common::in_a_subdirectory(a_file_changed_only_in_a_merge_resolution_is_named);
}

/// REQ-cli-067, REQ-records-006: an id that is not a valid change id is not shown as
/// typed, since it can hold anything; a valid one that names no change is.
#[test]
fn an_invalid_id_is_not_echoed() {
    let fixture = project(OLD_REQ, &["src/"]);
    let typed = "SYNTHETIC/secret value";
    let output = fixture.run(&["change", "ready", typed]);
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(!stderr.contains("SYNTHETIC"), "{stderr}");
    assert!(stderr.contains("chough change status"), "{stderr}");
    let output = fixture.run(&["change", "ready", "no-such-change"]);
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("no change `no-such-change` to read"),
        "{stderr}"
    );
}

/// REQ-cli-067 (the review of #311): a delta item whose body holds a short `### `
/// heading, such as `### Notes`, gives a report; the heading is body text, and the
/// command does not panic.
#[test]
fn a_short_heading_inside_a_delta_item_gives_a_report() {
    // An approved delta, so the report parses it to look for stale canonical text.
    let delta = "## MODIFIED\n\n### REQUIREMENT REQ-cli-001\n\nOld line.\n\n### Notes\n\nÜber die Änderung.\n";
    let fixture = project(OLD_REQ, &["specs/cli/requirements.md"]);
    fixture.write(&format!(".specsync/changes/{ID}/deltas/cli.md"), delta);
    approve(&fixture, delta, OLD_REQ);
    fixture.write("specs/cli/requirements.md", NEW_REQ);
    let output = fixture.run(&["change", "ready", ID]);
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stdout.starts_with("chough change ready demo\n"),
        "{stdout}{stderr}"
    );
    assert!(matches!(output.status.code(), Some(0 | 1)), "{stderr}");
    assert!(!stderr.contains("panicked"), "{stderr}");
}

/// A remote `origin` whose `main` and `HEAD` name `rev`, with no fetch: the default
/// branch the report compares with (REQ-cli-067, #406).
fn origin_main(fixture: &Fixture, rev: &str) {
    fixture.git(&[
        "remote",
        "add",
        "origin",
        "https://example.invalid/SYNTHETIC.git",
    ]);
    fixture.git(&["update-ref", "refs/remotes/origin/main", rev]);
    fixture.git(&[
        "symbolic-ref",
        "refs/remotes/origin/HEAD",
        "refs/remotes/origin/main",
    ]);
}

/// The fix for the one file outside `src/` these tests name.
const OWN_FIX: &str = "chough change answer demo affected_paths \"src/,own-outside.txt\"";

/// The change's own work on a branch `work` from the base: one file inside its paths and
/// one outside them.
fn own_work(fixture: &Fixture) {
    fixture.git(&["checkout", "-q", "-b", "work"]);
    fixture.write("src/owned.rs", "fn owned() {}\n");
    fixture.write("own-outside.txt", "own\n");
    fixture.git(&["add", "src/owned.rs", "own-outside.txt"]);
    fixture.git(&["commit", "-q", "-m", "the change's own work"]);
}

/// The default branch moves on: a file it changes and one it adds.
fn main_moves_on(fixture: &Fixture) -> String {
    fixture.git(&["checkout", "-q", "main"]);
    fixture.write("specs/cli/requirements.md", NEW_REQ);
    fixture.write("docs/from-main.md", "from main\n");
    fixture.git(&["add", "specs/cli/requirements.md", "docs/from-main.md"]);
    fixture.git(&["commit", "-q", "-m", "main moved on"]);
    let tip = head(fixture);
    fixture.git(&["checkout", "-q", "work"]);
    tip
}

/// #406 (REQ-cli-067): on a branch rebased onto the default branch after the change
/// recorded its base, a file only the default branch's commits changed is not named, and
/// a file outside the declared paths that the change's own commits changed is.
#[test]
fn after_a_rebase_onto_main_only_the_change_s_own_files_are_named() {
    let fixture = project(OLD_REQ, &["src/"]);
    let base = head(&fixture);
    own_work(&fixture);
    let tip = main_moves_on(&fixture);
    origin_main(&fixture, &tip);
    fixture.git(&["rebase", "-q", "main"]);
    write_change(&fixture, &base, "draft", &["src/"], false);
    assert_report(
        &fixture,
        &[(
            "changed file own-outside.txt is outside the declared paths",
            OWN_FIX,
        )],
    );
}

/// REQ-cli-093 (#584): in a subdirectory, committed files are read from the project too:
/// a declared path covers its files, and one outside them is named from the project.
#[test]
fn ready_reads_declared_paths_in_a_subdirectory() {
    common::in_a_subdirectory(after_a_rebase_onto_main_only_the_change_s_own_files_are_named);
}

/// #406: on a branch that squash-merged the default branch, a file whose content at HEAD
/// is the default branch's is not named, and the change's own file outside its paths is.
#[test]
fn after_a_squash_merge_of_main_only_the_change_s_own_files_are_named() {
    let fixture = project(OLD_REQ, &["src/"]);
    let base = head(&fixture);
    own_work(&fixture);
    let tip = main_moves_on(&fixture);
    origin_main(&fixture, &tip);
    fixture.git(&["merge", "-q", "--squash", "main"]);
    fixture.git(&["commit", "-q", "-m", "main, squashed"]);
    write_change(&fixture, &base, "draft", &["src/"], false);
    assert_report(
        &fixture,
        &[(
            "changed file own-outside.txt is outside the declared paths",
            OWN_FIX,
        )],
    );
}

/// #406: the comparison never switches the check off. With HEAD on the default branch,
/// or `origin/HEAD` naming HEAD's own branch, a file outside the declared paths that the
/// change changed is still named.
#[test]
fn on_the_default_branch_itself_the_change_s_files_are_still_named() {
    // Work done on main, with origin/main at HEAD.
    let fixture = project(OLD_REQ, &["src/"]);
    let base = head(&fixture);
    fixture.write("own-outside.txt", "own\n");
    fixture.git(&["add", "own-outside.txt"]);
    fixture.git(&["commit", "-q", "-m", "work on main"]);
    origin_main(&fixture, &head(&fixture));
    write_change(&fixture, &base, "draft", &["src/"], false);
    assert_report(
        &fixture,
        &[(
            "changed file own-outside.txt is outside the declared paths",
            OWN_FIX,
        )],
    );

    // origin/HEAD naming the branch HEAD is on, whose remote copy already holds the
    // file: origin/main is compared instead, so the file is still named.
    let fixture = project(OLD_REQ, &["src/"]);
    let base = head(&fixture);
    origin_main(&fixture, &base);
    own_work(&fixture);
    fixture.git(&["update-ref", "refs/remotes/origin/work", "HEAD"]);
    fixture.git(&[
        "symbolic-ref",
        "refs/remotes/origin/HEAD",
        "refs/remotes/origin/work",
    ]);
    fixture.write("src/later.rs", "fn later() {}\n");
    fixture.git(&["add", "src/later.rs"]);
    fixture.git(&["commit", "-q", "-m", "more own work"]);
    write_change(&fixture, &base, "draft", &["src/"], false);
    assert_report(
        &fixture,
        &[(
            "changed file own-outside.txt is outside the declared paths",
            OWN_FIX,
        )],
    );
}

/// #406: with a `base_commit` the repository does not have, the report says so, naming
/// it, prints no `fatal:` line, and counts from HEAD's merge base with the default
/// branch; with no default branch either, it names one finding that the changed files
/// could not be listed, never that nothing is missing.
#[test]
fn a_base_commit_the_repository_lacks_is_named_plainly() {
    let gone = "0123456789abcdef0123456789abcdef01234567";
    let fixture = project(OLD_REQ, &["src/"]);
    let base = head(&fixture);
    origin_main(&fixture, &base);
    own_work(&fixture);
    write_change(&fixture, gone, "draft", &["src/"], false);
    let output = fixture.run(&["change", "ready", ID]);
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        !stdout.contains("fatal") && !stderr.contains("fatal"),
        "{stdout}{stderr}"
    );
    assert!(
        stderr.contains(gone) && stderr.contains("not in this repository"),
        "{stderr}"
    );
    assert_eq!(
        stdout,
        report(&[(
            "changed file own-outside.txt is outside the declared paths",
            OWN_FIX
        )])
    );

    // No default branch: no remote and no local main.
    let fixture = project(OLD_REQ, &["src/"]);
    own_work(&fixture);
    fixture.git(&["branch", "-q", "-m", "main", "trunk"]);
    write_change(&fixture, gone, "draft", &["src/"], false);
    let output = fixture.run(&["change", "ready", ID]);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(!stdout.contains("Nothing is missing"), "{stdout}");
    assert!(!stdout.contains("fatal"), "{stdout}");
    assert!(
        stdout.contains(gone) && stdout.contains("could not be listed"),
        "{stdout}"
    );
    assert_eq!(output.status.code(), Some(1));
}

/// A dry-run document refusing `check` with `message`, and `fix` when given (#406).
fn refusing(check: &str, message: &str, fix: Option<&str>) -> String {
    let mut entry = serde_json::json!({"check": check, "result": "refused", "message": message});
    if let Some(fix) = fix {
        entry["fix"] = fix.into();
    }
    serde_json::json!({
        "id": ID,
        "dry_run": true,
        "would_approve": false,
        "checks": [
            {"check": "change", "result": "passed"},
            entry,
            {"check": "approval_record", "result": "skipped", "skipped_because": check},
        ],
    })
    .to_string()
}

/// REQ-cli-067 (#406, #307), TC-cli-ready-names-the-approval-dry-run-s-refusals: a check
/// SpecSync's approval dry run refuses is named in SpecSync's words with its fix shown
/// and never run; since REQ-cli-076 (CLI-3) a raw `specsync change
/// answer` fix is shown as the chough wrapper; a refused check without a fix names
/// `chough change ready` again; a skipped check is not a finding.
#[test]
fn a_refusal_of_the_approval_dry_run_is_named_with_its_fix() {
    let fixture = project(OLD_REQ, &["src/"]);
    let message = "no declared module canonically owns these affected paths: src/free.rs";
    let raw = "specsync change answer demo affected_specs \"<modules>\"";
    fixture.write(
        &format!(".specsync/changes/{ID}/dry-run.json"),
        &refusing("ownership", message, Some(raw)),
    );
    assert_report(
        &fixture,
        &[(
            &format!("the approval's ownership check refuses: {message}"),
            "chough change answer demo affected_specs \"<modules>\"",
        )],
    );
    let message = "the semantic delta for cli has no SHALL";
    fixture.write(
        &format!(".specsync/changes/{ID}/dry-run.json"),
        &refusing("deltas", message, None),
    );
    assert_report(
        &fixture,
        &[(
            &format!("the approval's deltas check refuses: {message}"),
            "chough change ready demo",
        )],
    );
}

/// REQ-cli-067 (#406, Q1 A), TC-cli-ready-leaves-the-delta-set-to-specsync: a missing
/// delta is named once, by SpecSync's dry run, and the module-set refusal stays
/// SpecSync's alone: ready has no delta-set rule of its own. Since
/// REQ-cli-076 (CLI-3) ready also names the missing file itself, with
/// its exact path and heading grammar, beside SpecSync's refusal.
#[test]
fn a_missing_delta_is_named_by_specsync_alone() {
    let fixture = project(OLD_REQ, &["src/"]);
    std::fs::remove_file(
        fixture
            .root()
            .join(format!(".specsync/changes/{ID}/deltas/cli.md")),
    )
    .unwrap();
    let message =
        "semantic delta modules must exactly match affected specs (missing: cli; extra: none)";
    fixture.write(
        &format!(".specsync/changes/{ID}/dry-run.json"),
        &refusing("deltas", message, None),
    );
    assert_report(
        &fixture,
        &[
            (
                "missing delta file .specsync/changes/demo/deltas/cli.md for affected spec cli",
                "create .specsync/changes/demo/deltas/cli.md with ## Added | ## Modified | ## Removed and ### REQUIREMENT <REQ-id> | ### SPEC SECTION <name>, then run chough change ready demo",
            ),
            (
                &format!("the approval's deltas check refuses: {message}"),
                "chough change ready demo",
            ),
        ],
    );
}

/// CLI-3 (REQ-cli-076), AC3: a missing delta file is named with its exact
/// path and the heading grammar the delta parser accepts, so a newcomer never learns
/// the schema by trial and error. The finding names the file; the module-set rule
/// stays SpecSync's. An empty delta file names the same finding: it carries no delta.
#[test]
fn a_missing_delta_file_is_named_with_its_path_and_heading_grammar() {
    let fixture = project(OLD_REQ, &["src/lib.rs"]);
    std::fs::remove_file(
        fixture
            .root()
            .join(format!(".specsync/changes/{ID}/deltas/cli.md")),
    )
    .unwrap();
    let finding = (
        "missing delta file .specsync/changes/demo/deltas/cli.md for affected spec cli",
        "create .specsync/changes/demo/deltas/cli.md with ## Added | ## Modified | ## Removed and ### REQUIREMENT <REQ-id> | ### SPEC SECTION <name>, then run chough change ready demo",
    );
    assert_report(&fixture, &[finding]);
    fixture.write(&format!(".specsync/changes/{ID}/deltas/cli.md"), "\n");
    assert_report(&fixture, &[finding]);
}

/// REQ-cli-067 (#406), TC-cli-ready-without-a-dry-run-names-6-4-0: a SpecSync that gives
/// no dry-run document names the approval as unchecked with the 6.4.0 install command,
/// and the report never says that nothing is missing.
#[test]
fn a_specsync_without_the_dry_run_names_the_install_command() {
    let fixture = project(OLD_REQ, &["src/"]);
    let output = fixture.run_with_env(&["change", "ready", ID], &[("READY_TEST_DRY_RUN", "none")]);
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(1), "{stdout}");
    assert!(!stdout.contains("Nothing is missing."), "{stdout}");
    assert!(
        stdout.contains("the approval could not be checked")
            && stdout.contains("Fix: `cargo install --locked specsync@6.6.0`"),
        "{stdout}"
    );
}

/// REQ-cli-067 (#406), TC-cli-ready-leaves-out-specsync-s-own-files: in a project that never
/// ran SpecSync's adoption, its own untracked `.specsync/change.lock` and
/// `.specsync/workflow-v2-baseline.json` are not outside the declared paths; another
/// untracked file there still is.
#[test]
fn specsync_s_own_untracked_files_are_not_outside_the_declared_paths() {
    let fixture = project(OLD_REQ, &["src/"]);
    fixture.write(".specsync/change.lock", "");
    fixture.write(".specsync/workflow-v2-baseline.json", "{}\n");
    fixture.write(".specsync/other.json", "{}\n");
    assert_report(
        &fixture,
        &[(
            "changed file .specsync/other.json is outside the declared paths",
            "chough change answer demo affected_paths \"src/,.specsync/other.json\"",
        )],
    );
}

/// REQ-cli-067 (#406, Q2 A), TC-cli-ready-leaves-out-another-change-s-work: with two active
/// changes on one branch, the other change's folder and the files it declares are not
/// named for this one; a file neither declares still is.
#[test]
fn another_active_change_s_work_is_not_this_change_s() {
    let fixture = project(OLD_REQ, &["src/"]);
    let base = head(&fixture);
    fixture.write(
        ".specsync/changes/other/state.json",
        &format!(
            "{{\"state\":\"draft\",\"base_commit\":\"{base}\",\"affected_specs\":[],\"affected_paths\":[\"docs/other.md\"],\"no_spec_change\":true,\"selected_artifacts\":[]}}\n"
        ),
    );
    fixture.write("docs/other.md", "the other change's work\n");
    fixture.write("docs/neither.md", "nobody's\n");
    fixture.commit("two changes' work");
    assert_report(
        &fixture,
        &[(
            "changed file docs/neither.md is outside the declared paths",
            "chough change answer demo affected_paths \"src/,docs/neither.md\"",
        )],
    );
}

/// REQ-cli-067 (#406, the tester's NFTMix case, Leif's "A"), TC-cli-ready-a-whole-project-scope-leaves-nothing-out:
/// another active change that declares the whole project (`.`) shows no file is its work,
/// so a file outside this change's paths is still named; that change's own folder is
/// still left out.
#[test]
fn another_change_declaring_the_whole_project_leaves_nothing_out() {
    let fixture = project(OLD_REQ, &["src/"]);
    let base = head(&fixture);
    fixture.write(
        ".specsync/changes/other/state.json",
        &format!(
            "{{\"state\":\"draft\",\"base_commit\":\"{base}\",\"affected_specs\":[],\"affected_paths\":[\".\"],\"no_spec_change\":true,\"selected_artifacts\":[]}}\n"
        ),
    );
    fixture.write("docs/outside.md", "outside this change's paths\n");
    fixture.commit("another change declares the whole project");
    assert_report(
        &fixture,
        &[(
            "changed file docs/outside.md is outside the declared paths",
            "chough change answer demo affected_paths \"src/,docs/outside.md\"",
        )],
    );
}

/// REQ-cli-067 (#404), TC-cli-ready-makes-no-hash-file: in a project with no
/// `.specsync/hashes.json`, the SpecSync check ready runs finds none.
#[test]
fn ready_makes_no_hash_file_for_specsync_to_find() {
    let fixture = project(OLD_REQ, &["src/"]);
    std::fs::remove_file(fixture.root().join(".specsync/hashes.json")).unwrap();
    fixture.commit("no hash file");
    let base = head(&fixture);
    write_change(&fixture, &base, "draft", &["src/"], false);
    let seen = tempfile::tempdir().unwrap();
    let log = seen.path().join("seen");
    let _ = fixture.run_with_env(
        &["change", "ready", ID],
        &[("READY_TEST_SEEN", log.to_str().unwrap())],
    );
    assert_eq!(std::fs::read_to_string(&log).unwrap(), "absent\n");
}

/// #509 (DRIVE-21): `chough change ready` rewrites every `specsync change answer` and
/// `specsync change approve` in dry-run refusals (including ownership and constraints
/// findings with embedded commands) to the `chough change` wrappers.
#[test]
fn ready_rewrites_specsync_answer_and_approve_in_ownership_and_constraints_findings() {
    let fixture = project(OLD_REQ, &["src/"]);
    let dry_run = serde_json::json!({
        "id": ID,
        "dry_run": true,
        "would_approve": false,
        "checks": [
            {
                "check": "ownership",
                "result": "refused",
                "message": "no declared module owns src/ready.rs; run `specsync change answer demo affected_specs 'cli'`",
                "fix": "run `specsync change answer demo affected_specs 'cli'`"
            },
            {
                "check": "definition",
                "result": "refused",
                "message": "interview incomplete (constraints); run `specsync change answer demo constraints none` then `specsync change approve demo`",
                "fix": "specsync change answer demo constraints none && specsync change approve demo --actor <name>"
            }
        ]
    })
    .to_string();
    fixture.write(&format!(".specsync/changes/{ID}/dry-run.json"), &dry_run);
    let output = fixture.run(&["change", "ready", ID]);
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(1), "{stdout}{stderr}");
    assert!(stderr.is_empty(), "{stderr}");
    assert!(!stdout.contains("specsync change answer"), "{stdout}");
    assert!(!stdout.contains("specsync change approve"), "{stdout}");
    assert!(
        stdout.contains("chough change answer demo affected_specs 'cli'"),
        "{stdout}"
    );
    assert!(
        stdout.contains("chough change answer demo constraints none"),
        "{stdout}"
    );
    assert!(
        stdout.contains("chough change approve demo --actor <name>"),
        "{stdout}"
    );
}

/// #530 (DRIVE-21): `chough change ready` rewrites `specsync change check`, `new`
/// and a full-prefix `ship` in dry-run findings and Fix lines to the chough
/// wrappers, and leaves the unwrapped `specsync change ship-status` step alone.
#[test]
fn ready_rewrites_check_new_and_ship_and_leaves_ship_status_alone() {
    let fixture = project(OLD_REQ, &["src/"]);
    let dry_run = serde_json::json!({
        "id": ID,
        "dry_run": true,
        "would_approve": false,
        "checks": [
            {
                "check": "coverage",
                "result": "refused",
                "message": "REQ-cli-001 has no case; cover them: specsync change new \"add cases\"",
                "fix": "cover them: specsync change new \"add cases\""
            },
            {
                "check": "verification",
                "result": "refused",
                "message": "run `specsync change check demo --commit`, then read `specsync change ship-status demo`",
                "fix": "specsync change check demo --commit && specsync change ship demo --close-gate Review && specsync change ship-status demo"
            }
        ]
    })
    .to_string();
    fixture.write(&format!(".specsync/changes/{ID}/dry-run.json"), &dry_run);
    let output = fixture.run(&["change", "ready", ID]);
    let stdout = String::from_utf8(output.stdout).unwrap();
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(1), "{stdout}{stderr}");
    assert!(!stdout.contains("specsync change check"), "{stdout}");
    assert!(!stdout.contains("specsync change new"), "{stdout}");
    assert!(!stdout.contains("specsync change ship "), "{stdout}");
    assert!(
        stdout.contains("chough change check demo --commit"),
        "{stdout}"
    );
    assert!(stdout.contains("chough change new"), "{stdout}");
    assert!(
        stdout.contains("chough change ship demo --close-gate Review"),
        "{stdout}"
    );
    // ship-status is the unwrapped step: it stays as SpecSync named it, never
    // wearing a chough wrapper that does not exist.
    assert!(
        stdout.contains("specsync change ship-status demo"),
        "{stdout}"
    );
    assert!(!stdout.contains("chough change ship-status"), "{stdout}");
}

/// #509: `chough change answer <id> affected_paths <value>` notes on stderr when
/// replacing existing declared paths, warns when none of the supplied paths exist on
/// disk and none were previously declared, and leaves stdout and exit code unchanged.
#[test]
fn change_answer_affected_paths_warns_on_replacement_and_missing_paths() {
    let fixture = project(OLD_REQ, &["src/a.rs", "src/b.rs"]);
    fixture.write("src/real.rs", "fn real() {}\n");

    // Replacing 2 previously declared paths with 1 path.
    let output = fixture.run(&["change", "answer", ID, "affected_paths", "src/real.rs"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "{}\n");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("chough: replaced 2 declared affected_paths with 1 path(s)"),
        "{stderr}"
    );

    // No previously declared paths + nonexistent probe path `x`.
    let base = head(&fixture);
    write_change(&fixture, &base, "draft", &[], false);
    let output = fixture.run(&["change", "answer", ID, "affected_paths", "x"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(String::from_utf8(output.stdout).unwrap(), "{}\n");
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(
        stderr.contains("chough: warning: none of the supplied affected_paths exist on disk"),
        "{stderr}"
    );

    // No previously declared paths + existing path emits no warning or replacement note.
    let output = fixture.run(&["change", "answer", ID, "affected_paths", "src/real.rs"]);
    assert_eq!(output.status.code(), Some(0));
    let stderr = String::from_utf8(output.stderr).unwrap();
    assert!(!stderr.contains("chough: replaced"), "{stderr}");
    assert!(!stderr.contains("chough: warning:"), "{stderr}");
}

/// #511: pre-approval warning when `skills/chough-workflow/` is declared without
/// existing companion files, with no false positive on repos without those files.
#[test]
fn ready_warns_on_missing_skill_companion_paths_only_when_they_exist() {
    // Repo without companion files: no false positive.
    let fixture = project(OLD_REQ, &["skills/chough-workflow/SKILL.md"]);
    assert_report(&fixture, &[]);

    // Repo with companion files present: warns until declared in affected_paths.
    fixture.write("src/skill.rs", "// skill\n");
    fixture.write("tests/fixtures/skill-releases/manifest.json", "{}\n");
    fixture.write("tests/skill_releases.rs", "// test\n");
    fixture.commit("add skill companion files");
    let base = head(&fixture);
    write_change(
        &fixture,
        &base,
        "draft",
        &["skills/chough-workflow/SKILL.md"],
        false,
    );
    assert_report(
        &fixture,
        &[(
            "affected_paths includes skills/chough-workflow/ without companion path(s): src/skill.rs, tests/fixtures/skill-releases/manifest.json, tests/skill_releases.rs",
            "chough change answer demo affected_paths \"skills/chough-workflow/SKILL.md,src/skill.rs,tests/fixtures/skill-releases/manifest.json,tests/skill_releases.rs\"",
        )],
    );

    // Once all companion paths are declared, the warning clears.
    write_change(
        &fixture,
        &base,
        "draft",
        &[
            "skills/chough-workflow/SKILL.md",
            "src/skill.rs",
            "tests/fixtures/skill-releases/manifest.json",
            "tests/skill_releases.rs",
        ],
        false,
    );
    assert_report(&fixture, &[]);
}

/// #511: pre-approval warning when a declared `src/*.rs` file is absent from every
/// `specs/*/*.spec.md` `files:` list, with no false positive on repos without specs.
#[test]
fn ready_warns_on_uncovered_src_file_only_when_specs_exist() {
    // Repo without any `specs/*/*.spec.md`: no false positive.
    let fixture = project(OLD_REQ, &["src/new_mod.rs"]);
    assert_report(&fixture, &[]);

    // Repo with a `specs/cli/cli.spec.md` that does not list `src/new_mod.rs`.
    fixture.write(
        "specs/cli/cli.spec.md",
        "---\nmodule: cli\nversion: 1\nstatus: active\nfiles:\n  - src/main.rs\n---\n\n# CLI\n",
    );
    fixture.commit("add cli spec");
    let base = head(&fixture);
    write_change(&fixture, &base, "draft", &["src/new_mod.rs"], false);
    assert_report(
        &fixture,
        &[(
            "declared path src/new_mod.rs is in no specs/*/*.spec.md files: list; specsync check --require-coverage 100 will require adding it to a spec's files:",
            "add src/new_mod.rs to a specs/<module>/<module>.spec.md files: list and include that spec in affected_paths",
        )],
    );

    // Once `src/new_mod.rs` is listed in `files:`, the warning clears.
    fixture.write(
        "specs/cli/cli.spec.md",
        "---\nmodule: cli\nversion: 1\nstatus: active\nfiles:\n  - src/main.rs\n  - src/new_mod.rs\n---\n\n# CLI\n",
    );
    fixture.commit("cover new_mod.rs");
    let base = head(&fixture);
    write_change(&fixture, &base, "draft", &["src/new_mod.rs"], false);
    assert_report(&fixture, &[]);
}

/// #511: pre-approval warning when a delta modifies a requirement ID mentioned in
/// `tests/spec_split.rs` and `tests/spec_split.rs` is not in `affected_paths`, with no
/// false positive on repos without `tests/spec_split.rs`.
#[test]
fn ready_warns_when_delta_modifies_requirement_in_spec_split_test() {
    // Repo without `tests/spec_split.rs`: no false positive.
    let fixture = project(OLD_REQ, &["specs/cli/requirements.md"]);
    fixture.write(
        &format!(".specsync/changes/{ID}/deltas/cli.md"),
        "## MODIFIED\n\n### REQUIREMENT REQ-cli-001\n\nUpdated requirement.\n",
    );
    assert_report(&fixture, &[]);

    // Repo with `tests/spec_split.rs` mentioning `REQ-cli-001`.
    fixture.write(
        "tests/spec_split.rs",
        "const MOVED: [(&str, &str); 1] = [(\"REQ-cli-001\", \"digest\")];\n",
    );
    fixture.commit("add spec_split test");
    let base = head(&fixture);
    write_change(
        &fixture,
        &base,
        "draft",
        &["specs/cli/requirements.md"],
        false,
    );
    fixture.write(
        &format!(".specsync/changes/{ID}/deltas/cli.md"),
        "## MODIFIED\n\n### REQUIREMENT REQ-cli-001\n\nUpdated requirement.\n",
    );
    assert_report(
        &fixture,
        &[(
            "delta modifies REQ-cli-001 mentioned in tests/spec_split.rs; tests/spec_split.rs is not in affected_paths and will need its digest updated",
            "chough change answer demo affected_paths \"specs/cli/requirements.md,tests/spec_split.rs\"",
        )],
    );

    // Once `tests/spec_split.rs` is in `affected_paths`, the warning clears.
    write_change(
        &fixture,
        &base,
        "draft",
        &["specs/cli/requirements.md", "tests/spec_split.rs"],
        false,
    );
    fixture.write(
        &format!(".specsync/changes/{ID}/deltas/cli.md"),
        "## MODIFIED\n\n### REQUIREMENT REQ-cli-001\n\nUpdated requirement.\n",
    );
    assert_report(&fixture, &[]);
}

/// REQ-cli-087 (fix-543), TC-cli-req-id-registry-collision AC1: a delta whose new
/// requirement id another open change's delta also claims is refused, exit non-zero,
/// naming the conflicting change and the colliding id. The registry is read-only: the
/// refusal saves nothing.
#[test]
fn a_req_id_claimed_by_another_open_change_is_refused_with_the_conflict_named() {
    let fixture = project(OLD_REQ, &["src/"]);
    let base = head(&fixture);
    fixture.write(
        ".specsync/changes/other/state.json",
        &format!(
            "{{\"state\":\"draft\",\"base_commit\":\"{base}\",\"affected_specs\":[],\"affected_paths\":[],\"no_spec_change\":true,\"selected_artifacts\":[]}}\n"
        ),
    );
    fixture.write(
        ".specsync/changes/other/deltas/cli.md",
        "## ADDED\n\n### REQUIREMENT REQ-cli-067\n\nThe other change's claim.\n",
    );
    fixture.commit("another change claims the same id");
    let refused = fixture.fails(&["change", "ready", ID]);
    assert!(refused.contains("REQ-cli-067"), "{refused}");
    assert!(refused.contains("other"), "{refused}");
    assert!(refused.contains("already claimed"), "{refused}");
    assert!(refused.contains("refused:req-id-registry"), "{refused}");
}

/// REQ-cli-087 (fix-543), TC-cli-req-id-registry-collision AC2: a delta proposing an
/// id at or below the tracked family maximum (read from the canonical specs and the
/// history fragments) is refused with the maximum named.
#[test]
fn a_req_id_at_or_below_the_tracked_maximum_is_refused() {
    let fixture = project("### REQ-cli-090\n\nTracked already.\n", &["src/"]);
    let refused = fixture.fails(&["change", "ready", ID]);
    assert!(refused.contains("REQ-cli-067"), "{refused}");
    assert!(
        refused.contains("not above the tracked maximum"),
        "{refused}"
    );
    assert!(refused.contains("REQ-cli-090"), "{refused}");
    assert!(refused.contains("refused:req-id-registry"), "{refused}");
}

/// REQ-cli-087 (fix-543), TC-cli-req-id-registry-collision AC3: a delta whose new ids
/// are unique among open changes and above the tracked maximum passes ready unchanged.
#[test]
fn unique_above_maximum_ids_pass() {
    let fixture = project(OLD_REQ, &["src/"]);
    let base = head(&fixture);
    fixture.write(
        ".specsync/changes/other/state.json",
        &format!(
            "{{\"state\":\"draft\",\"base_commit\":\"{base}\",\"affected_specs\":[],\"affected_paths\":[],\"no_spec_change\":true,\"selected_artifacts\":[]}}\n"
        ),
    );
    fixture.write(
        ".specsync/changes/other/deltas/cli.md",
        "## ADDED\n\n### REQUIREMENT REQ-cli-070\n\nThe other change's own id.\n",
    );
    fixture.commit("another change holds a different id");
    // demo's REQ-cli-067 is unique among the open changes and above the tracked
    // maximum, so the registry adds nothing to the report.
    let output = fixture.run(&["change", "ready", ID]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert!(stdout.contains("Nothing is missing."), "{stdout}");
    assert!(!stdout.contains("req-id"), "{stdout}");
}
