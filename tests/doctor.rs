//! `chough doctor` finds and fixes the Chough debt that stops a fresh worktree from
//! entering Chough (REQ-cli-055, REQ-history-012, DRIVE-17).

mod common;

use common::Fixture;
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

/// Run `chough doctor` with `args`, returning its exit code and JSON report.
fn doctor(fixture: &Fixture, args: &[&str]) -> (i32, Value) {
    let mut all = vec!["doctor"];
    all.extend_from_slice(args);
    let output = fixture.run(&all);
    let stdout = String::from_utf8_lossy(&output.stdout);
    let report = serde_json::from_str(&stdout).unwrap_or_else(|error| {
        panic!(
            "{all:?}: {error}: stdout {stdout} stderr {}",
            String::from_utf8_lossy(&output.stderr)
        )
    });
    (output.status.code().unwrap_or(-1), report)
}

/// The findings of `report` as (kind, target, status) triples, sorted.
fn findings(report: &Value) -> Vec<(String, String, String)> {
    let mut found: Vec<_> = report["findings"]
        .as_array()
        .unwrap_or_else(|| panic!("{report:#}"))
        .iter()
        .map(|finding| {
            (
                finding["kind"].as_str().unwrap().to_string(),
                finding["target"].as_str().unwrap().to_string(),
                finding["status"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    found.sort();
    found
}

fn triple(kind: &str, target: &str, status: &str) -> (String, String, String) {
    (kind.to_string(), target.to_string(), status.to_string())
}

/// Every file under `.chough/` with its bytes, so a test can show nothing changed.
fn snapshot(fixture: &Fixture) -> BTreeMap<String, Vec<u8>> {
    fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(base, &path, out);
            } else {
                let name = path.strip_prefix(base).unwrap().display().to_string();
                out.insert(name, fs::read(&path).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    let root = fixture.root();
    walk(root, &root.join(".chough"), &mut out);
    out
}

/// A `specsync` on PATH that records any call and fails, so a test sees a native read.
#[cfg(unix)]
fn no_native_reads(fixture: &Fixture) {
    fixture.write(
        "bin/specsync",
        "#!/bin/sh\necho \"$*\" >>.native-calls\nexit 2\n",
    );
    fixture.executable("bin/specsync");
}

/// Set session `key`'s native change and archive that change on HEAD.
fn finalized_change(fixture: &Fixture, key: &str, change: &str) {
    fixture.ok(&["session", "use", key]);
    fixture.set_front("native_change", change);
    fixture.write(
        &format!(".specsync/archive/changes/2026-11-06-{change}/finalization.json"),
        &format!("{{\"schema_version\": 2, \"change_id\": \"{change}\", \"timestamp\": 700}}\n"),
    );
}

/// Alpha's native change is archived at stage intent; beta reached done; gamma is open
/// work; the pointer names a session that does not exist.
fn indebted(fixture: &Fixture) {
    fixture.ok(&["session", "new", "alpha", "--objective", "Ship alpha"]);
    fixture.ok(&["session", "new", "beta", "--objective", "Ship beta"]);
    fixture.ok(&["session", "new", "gamma", "--objective", "Ship gamma"]);
    finalized_change(fixture, "alpha", "ch-alpha");
    fixture.ok(&["session", "use", "beta"]);
    fixture.set_front("stage", "done");
    fixture.write(".chough/local/active-session", "ghost\n");
}

/// DRIVE-17: with no flag the doctor reports each finding and its fix, as `--dry-run`
/// does, changes nothing, makes no native read, and exits 1 while there is debt.
#[cfg(unix)]
#[test]
fn doctor_reports_debt_and_changes_nothing() {
    let fixture = Fixture::new();
    indebted(&fixture);
    no_native_reads(&fixture);
    let before = snapshot(&fixture);
    let (code, report) = doctor(&fixture, &[]);
    assert_eq!(code, 1, "{report:#}");
    assert_eq!(report["mode"], "report", "{report:#}");
    assert_eq!(
        findings(&report),
        vec![
            triple("finished_session", &fixture.id_of("alpha"), "found"),
            triple("finished_session", &fixture.id_of("beta"), "found"),
            triple("stale_pointer", "ghost", "found"),
        ],
        "{report:#}"
    );
    for finding in report["findings"].as_array().unwrap() {
        assert!(
            finding["fix"]
                .as_str()
                .is_some_and(|fix| fix.starts_with("chough ")),
            "{finding:#}"
        );
        assert_eq!(finding["decision"], false, "{finding:#}");
    }
    let (code, dry) = doctor(&fixture, &["--dry-run"]);
    assert_eq!(code, 1, "{dry:#}");
    assert_eq!(dry["mode"], "dry-run", "{dry:#}");
    assert_eq!(findings(&dry), findings(&report), "{dry:#}");
    assert_eq!(snapshot(&fixture), before);
    assert!(!fixture.exists(".native-calls"));
}

/// DRIVE-17: `--fix` archives finished sessions byte for byte and removes the stale
/// pointer; open work stays; a second run is clean and exits 0. Like a fresh clone, the
/// fixture has the merge lines but no drivers, so `--fix` also sets them (REQ-cli-047).
#[cfg(unix)]
#[test]
fn doctor_fix_archives_finished_sessions_and_removes_a_stale_pointer() {
    let fixture = Fixture::new();
    indebted(&fixture);
    // The merge lines `chough init` declares; the drivers are unset, as in a fresh clone.
    fixture.write(
        ".gitattributes",
        ".chough/bugs/*.md merge=chough-bug\nknowledge/index.md merge=chough-generated\n\
         knowledge/journal/feed.xml merge=chough-generated\n",
    );
    // Committed, so archiving removes the finished sessions' folders (REQ-records-012).
    fixture.commit("finished sessions");
    no_native_reads(&fixture);
    let gamma = fixture.read(&fixture.session_file_of("gamma"));
    let (code, report) = doctor(&fixture, &["--fix"]);
    assert_eq!(code, 0, "{report:#}");
    assert_eq!(report["mode"], "fix", "{report:#}");
    assert_eq!(
        findings(&report),
        vec![
            triple("finished_session", &fixture.id_of("alpha"), "fixed"),
            triple("finished_session", &fixture.id_of("beta"), "fixed"),
            triple("merge_drivers", "merge.chough-bug.driver", "fixed"),
            triple("stale_pointer", "ghost", "fixed"),
        ],
        "{report:#}"
    );
    assert!(fixture.is_archived("alpha") && fixture.is_archived("beta"));
    assert_eq!(fixture.session_json("alpha")["outcome"], "done");
    assert_eq!(fixture.read(&fixture.session_file_of("gamma")), gamma);
    assert!(!fixture.exists(".chough/local/active-session"));
    // With the debt gone, a fresh worktree enters Chough: gamma is the only open session.
    fixture.ok(&["checkpoint", "--decision", "gamma decision"]);
    let (code, clean) = doctor(&fixture, &[]);
    assert_eq!(code, 0, "{clean:#}");
    assert_eq!(clean["findings"], serde_json::json!([]), "{clean:#}");
    assert!(!fixture.exists(".native-calls"));
}

/// REQ-records-010: a 0.5.x `.chough/session.json` means the project is not migrated;
/// doctor reports it with `chough migrate` as the fix, never migrates itself, and its
/// --fix changes nothing.
#[cfg(unix)]
#[test]
fn doctor_reports_an_unmigrated_checkpoint_and_never_migrates() {
    let fixture = Fixture::new();
    fixture.write(".chough/session.json", "{\"schema_version\": 2}\n");
    no_native_reads(&fixture);
    let before = snapshot(&fixture);
    let (code, report) = doctor(&fixture, &[]);
    assert_eq!(code, 1, "{report:#}");
    assert_eq!(report["findings"][0]["kind"], "unmigrated", "{report:#}");
    assert_eq!(
        report["findings"][0]["target"], ".chough/session.json",
        "{report:#}"
    );
    assert_eq!(report["findings"][0]["fix"], "chough migrate", "{report:#}");
    let (code, fixed) = doctor(&fixture, &["--fix"]);
    assert_eq!(code, 1, "{fixed:#}");
    // Only Git-ignored local state (the writer lock) may appear.
    let mut after = snapshot(&fixture);
    after.retain(|path, _| !path.starts_with(".chough/local/"));
    assert_eq!(after, before);
    assert!(fixture.fails(&["next"]).contains("refused:unmigrated"));
    assert!(!fixture.exists(".native-calls"));
}

/// DRIVE-17: withdrawing a stale gate and closing unfinished work are decisions. Without
/// `--reason` the doctor skips them and reports them as skipped, still applying the
/// other fixes; with `--reason` it withdraws the gate without recording a human
/// decision and closes the named session with the reason.
#[cfg(unix)]
#[test]
fn doctor_decision_fixes_need_a_reason_and_record_no_human_decision() {
    let fixture = Fixture::new();
    fixture.ok(&["session", "new", "alpha", "--objective", "Ship alpha"]);
    fixture.ok(&[
        "checkpoint",
        "--awaiting-human",
        "Native approval of ch-alpha",
    ]);
    fixture.ok(&["session", "new", "gamma", "--objective", "Abandoned work"]);
    fixture.ok(&["session", "new", "delta", "--objective", "Live work"]);
    finalized_change(&fixture, "alpha", "ch-alpha");
    no_native_reads(&fixture);
    let alpha = fixture.read(&fixture.session_file_of("alpha"));
    let gamma = fixture.read(&fixture.session_file_of("gamma"));

    let (code, skipped) = doctor(&fixture, &["--fix", "--close", "gamma"]);
    assert_eq!(code, 1, "{skipped:#}");
    assert_eq!(
        findings(&skipped),
        vec![
            triple("stale_gates", &fixture.id_of("alpha"), "skipped"),
            triple("unfinished_session", &fixture.id_of("gamma"), "skipped"),
        ],
        "{skipped:#}"
    );
    for finding in skipped["findings"].as_array().unwrap() {
        assert_eq!(finding["decision"], true, "{finding:#}");
        assert!(
            finding["fix"]
                .as_str()
                .is_some_and(|fix| fix.contains("--reason")),
            "{finding:#}"
        );
    }
    assert_eq!(fixture.read(&fixture.session_file_of("alpha")), alpha);
    assert_eq!(fixture.read(&fixture.session_file_of("gamma")), gamma);

    let (code, fixed) = doctor(
        &fixture,
        &[
            "--fix",
            "--close",
            "gamma",
            "--reason",
            "Superseded; ch-alpha is archived",
        ],
    );
    assert_eq!(code, 0, "{fixed:#}");
    assert_eq!(
        findings(&fixed),
        vec![
            triple("finished_session", &fixture.id_of("alpha"), "fixed"),
            triple("stale_gates", &fixture.id_of("alpha"), "fixed"),
            triple("unfinished_session", &fixture.id_of("gamma"), "fixed"),
        ],
        "{fixed:#}"
    );
    let archived = fixture.session_json("alpha");
    assert_eq!(
        archived["awaiting_human"],
        serde_json::json!([]),
        "{archived:#}"
    );
    // #250: each withdrawn gate's Timeline entry carries the reason, in the archived
    // story too, and doctor's JSON echoes it on the decisions it applied.
    let story = fixture.read(&format!(
        ".chough/archive/sessions/{}.md",
        fixture.id_of("alpha")
    ));
    let closed_entry = story
        .find("· gate-closed ·")
        .unwrap_or_else(|| panic!("no gate-closed entry: {story}"));
    let after = &story[closed_entry..];
    let entry_end = after.find("\n- ").unwrap_or(after.len());
    assert!(
        after[..entry_end].contains("  - withdrawn: Superseded; ch-alpha is archived"),
        "{}",
        &after[..entry_end]
    );
    for finding in fixed["findings"].as_array().unwrap() {
        let echoed = finding["decision_reason"].as_str();
        if finding["decision"] == true {
            assert_eq!(
                echoed,
                Some("Superseded; ch-alpha is archived"),
                "{finding:#}"
            );
        } else {
            assert_eq!(echoed, None, "{finding:#}");
        }
    }
    // Withdrawing a gate records no human decision. The one decision the archived story
    // holds is #460's automatic record that the session never walked its stages; it
    // records no human and cites no gate.
    let decisions: Vec<&str> = archived["decisions"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|decision| decision.as_str())
        .collect();
    assert!(
        !decisions
            .iter()
            .any(|text| text.contains("ch-alpha") && !text.starts_with("Finished without walking")),
        "{archived:#}"
    );
    assert!(
        decisions.iter().any(|text| text
            .starts_with("Finished without walking design, plan, build, test and accept")),
        "#460 did not record the stages alpha never walked: {archived:#}"
    );
    let closed = fixture.session_json("gamma");
    assert!(
        closed["decisions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|decision| decision
                .as_str()
                .is_some_and(|text| text.contains("Superseded; ch-alpha is archived"))),
        "{closed:#}"
    );
    assert!(!fixture.is_archived("delta"));
    assert!(!fixture.exists(".native-calls"));
}

/// DRIVE-17: a finished session with unfolded inbox entries is not archived, so its
/// entries are not stranded; it is reported as skipped, naming `chough inbox fold`.
#[cfg(unix)]
#[test]
fn doctor_fix_keeps_a_finished_session_with_unfolded_entries_open() {
    let fixture = Fixture::new();
    fixture.ok(&["session", "new", "alpha", "--objective", "Ship alpha"]);
    fixture.ok(&["session", "new", "beta", "--objective", "Ship beta"]);
    finalized_change(&fixture, "alpha", "ch-alpha");
    fixture.ok(&[
        "inbox",
        "add",
        "--session",
        "alpha",
        "--from",
        "worker",
        "--kind",
        "decision",
        "--text",
        "Fold me first",
    ]);
    no_native_reads(&fixture);
    let alpha = fixture.read(&fixture.session_file_of("alpha"));
    let (code, report) = doctor(&fixture, &["--fix"]);
    assert_eq!(code, 1, "{report:#}");
    assert_eq!(
        findings(&report),
        vec![triple(
            "finished_session",
            &fixture.id_of("alpha"),
            "skipped"
        )],
        "{report:#}"
    );
    assert!(
        report["findings"][0]["fix"]
            .as_str()
            .is_some_and(|fix| fix.contains("chough inbox fold")),
        "{report:#}"
    );
    assert_eq!(fixture.read(&fixture.session_file_of("alpha")), alpha);
    assert!(!fixture.exists(".native-calls"));
}

/// A `.specsync/sdd.json` that lists `entries` in `verification_ignored_paths`.
fn policy(entries: &[&str]) -> String {
    format!(
        "{{\n  \"version\": 2,\n  \"enabled\": true,\n  \"verification_ignored_paths\": {}\n}}\n",
        serde_json::to_string(entries).unwrap()
    )
}

/// The `records_in_verification` finding of `report`, if any.
fn exclusions_finding(report: &Value) -> Option<Value> {
    report["findings"]
        .as_array()
        .into_iter()
        .flatten()
        .find(|finding| finding["kind"] == "records_in_verification")
        .cloned()
}

/// REQ-records-014, TC-records-doctor-names-missing-exclusions: with a record prefix
/// missing from `verification_ignored_paths`, `chough doctor` reports
/// `records_in_verification` naming the missing entries, the SpecSync version and that
/// adding them is an ordinary reviewed change, and writes nothing, even with `--fix`;
/// with all three listed it reports nothing; `.specsync/sdd.json` is byte-identical after
/// every Chough command.
#[test]
fn doctor_names_the_missing_verification_exclusions() {
    let fixture = Fixture::new();
    fixture.init();
    // No policy: no SDD verification for Chough's records to stale, so no finding.
    let (code, report) = doctor(&fixture, &[]);
    assert_eq!(code, 0, "{report:#}");
    assert!(exclusions_finding(&report).is_none(), "{report:#}");

    let partial = policy(&[".chough/sessions/"]);
    fixture.write(".specsync/sdd.json", &partial);
    // `--fix` takes the project lock in the Git-ignored `.chough/local/`; records only.
    let records = || {
        let mut files = snapshot(&fixture);
        files.retain(|name, _| !name.starts_with(".chough/local/"));
        files
    };
    let before = records();
    for args in [&[][..], &["--dry-run"][..], &["--fix"][..]] {
        let (code, report) = doctor(&fixture, args);
        assert_eq!(code, 1, "{args:?}: {report:#}");
        let finding = exclusions_finding(&report).unwrap_or_else(|| panic!("{report:#}"));
        assert_eq!(finding["target"], ".specsync/sdd.json", "{finding:#}");
        assert_eq!(
            finding["missing"],
            serde_json::json!([".chough/archive/", ".chough/bugs/"]),
            "{finding:#}"
        );
        assert_eq!(finding["specsync"], "6.1.2 and later", "{finding:#}");
        let advice = finding["advice"].as_str().unwrap_or_default();
        assert!(
            advice.contains(".chough/archive/, .chough/bugs/")
                && advice.contains("ordinary reviewed change")
                && advice.contains("never writes"),
            "{advice}"
        );
        let status = if args == ["--fix"] {
            "skipped"
        } else {
            "found"
        };
        assert_eq!(finding["status"], status, "{finding:#}");
        assert_eq!(fixture.read(".specsync/sdd.json"), partial, "{args:?}");
        assert_eq!(records(), before, "{args:?} wrote a record under .chough/");
    }

    // A broader entry hides case definitions too; the finding says so.
    fixture.write(".specsync/sdd.json", &policy(&[".chough/"]));
    let (_, report) = doctor(&fixture, &[]);
    let advice = exclusions_finding(&report).unwrap_or_else(|| panic!("{report:#}"))["advice"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(
        advice.contains(".chough/ also leaves .chough/cases/"),
        "{advice}"
    );

    let complete = policy(&[".chough/archive/", ".chough/bugs/", ".chough/sessions/"]);
    fixture.write(".specsync/sdd.json", &complete);
    let (code, report) = doctor(&fixture, &[]);
    assert!(exclusions_finding(&report).is_none(), "{report:#}");
    assert_eq!(code, 0, "{report:#}");
    for args in [
        &["next", "--json"][..],
        &["status", "--json"][..],
        &["context", "--json"][..],
        &["checkpoint", "--completed", "SYNTHETIC: a step"][..],
        &["doctor", "--fix"][..],
    ] {
        fixture.run(args);
        assert_eq!(fixture.read(".specsync/sdd.json"), complete, "{args:?}");
    }
}

/// REQ-records-014: `chough next` says when Chough's writes are safe, at any point with
/// the three entries in force and commit-first without them, and `chough init` prints the
/// doctor's advice while an entry is missing.
#[test]
fn next_says_when_chough_writes_are_safe_and_init_gives_the_advice() {
    let fixture = Fixture::new();
    fixture.write(".specsync/sdd.json", &policy(&[]));
    let init = fixture.ok(&[
        "init",
        "--objective",
        "SYNTHETIC objective",
        "--intent-scope",
        "LIFE",
    ]);
    let advice = init["records_in_verification"].as_str().unwrap_or_default();
    assert!(
        advice.contains(".chough/sessions/, .chough/archive/, .chough/bugs/")
            && advice.contains("6.1.2 and later")
            && advice.contains("ordinary reviewed change"),
        "{init:#}"
    );
    let next = fixture.ok(&["next", "--json"]);
    assert_eq!(next["chough_writes"]["state"], "commit-first", "{next:#}");
    let text = String::from_utf8_lossy(&fixture.run(&["next"]).stdout).into_owned();
    assert!(
        text.contains("Chough writes: commit Chough's records before `chough change check <id>` and write nothing under .chough/ until finalize"),
        "{text}"
    );

    fixture.write(
        ".specsync/sdd.json",
        &policy(&[".chough/archive/", ".chough/bugs/", ".chough/sessions/"]),
    );
    let next = fixture.ok(&["next", "--json"]);
    assert_eq!(next["chough_writes"]["state"], "any-point", "{next:#}");
    let text = String::from_utf8_lossy(&fixture.run(&["next"]).stdout).into_owned();
    assert!(
        text.contains("may be written and committed at any point of the native order"),
        "{text}"
    );
    let fresh = Fixture::new();
    fresh.write(
        ".specsync/sdd.json",
        &policy(&[".chough/archive/", ".chough/bugs/", ".chough/sessions/"]),
    );
    let init = fresh.ok(&["init"]);
    assert!(init["records_in_verification"].is_null(), "{init:#}");
}

/// The findings of `kind` in `report`.
fn of_kind(report: &Value, kind: &str) -> Vec<Value> {
    report["findings"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|finding| finding["kind"] == kind)
        .cloned()
        .collect()
}

/// REQ-history-012 `leak`: a committed record holding a home path is a finding by file,
/// line and kind, never the path; `--fix` alone skips it naming `--redact`, and `--fix
/// --redact` replaces the match in place, which is not a decision.
#[test]
fn doctor_reports_a_committed_leak_and_redacts_it_only_with_redact() {
    let fixture = Fixture::new();
    fixture.init();
    let story = ".chough/archive/sessions/2026-01-01-old.md";
    let text = "---\nkind: session\nid: 2026-01-01-old\n---\n# Old\n\nRan in /Users/SYNTHETIC-person/app.\n";
    fixture.write(story, text);
    fixture.commit("an old story");
    let (code, report) = doctor(&fixture, &[]);
    assert_eq!(code, 1, "{report:#}");
    assert!(
        !report.to_string().contains("SYNTHETIC-person"),
        "{report:#}"
    );
    let leaks = of_kind(&report, "leak");
    assert_eq!(leaks.len(), 1, "{report:#}");
    assert_eq!(leaks[0]["target"], story);
    assert_eq!(leaks[0]["line"], 7);
    assert_eq!(leaks[0]["match"], "home-path");
    assert_eq!(leaks[0]["decision"], false);

    let (_, fixed) = doctor(&fixture, &["--fix"]);
    let leak = &of_kind(&fixed, "leak")[0];
    assert_eq!(leak["status"], "skipped", "{fixed:#}");
    assert!(
        leak["reason"]
            .as_str()
            .unwrap_or_default()
            .contains("--redact")
    );
    assert_eq!(fixture.read(story), text);

    let (_, fixed) = doctor(&fixture, &["--fix", "--redact"]);
    assert_eq!(of_kind(&fixed, "leak")[0]["status"], "fixed", "{fixed:#}");
    assert_eq!(
        fixture.read(story),
        text.replace("/Users/SYNTHETIC-person/app", "<redacted:home-path>")
    );
    let (_, again) = doctor(&fixture, &[]);
    assert!(of_kind(&again, "leak").is_empty(), "{again:#}");
}

/// REQ-records-006, TC-records-doctor-case-temp-paths-are-not-leaks: a path under `/tmp/`
/// or `/private/tmp/` in a case definition is a deliberate test setting, such as a case's
/// own `XDG_DATA_HOME`, so doctor reports no leak for it and offers no `--redact`; a home
/// path in the same file is still a finding, and so is a temporary path in a story.
#[test]
fn a_temporary_path_in_a_case_definition_is_not_a_leak() {
    let fixture = Fixture::new();
    fixture.init();
    let cases = ".chough/cases/cli.temp-data.cases.toml";
    let text = r#"profile = "chough-testing/1"
module = "cli"

[[case]]
id = "TC-cli-temp-data"
title = "A case with its own data folder"
status = "active"
track = "functional"
method = "automated"
criteria = ["LIFE-1"]
requirements = ["REQ-cli-001"]
paths = ["src/"]
environments = ["local"]
artifacts = ["test-log"]
expected = ["passes"]

[case.bind]
adapter = "command"
argv = ["env", "SCRATCH=/private/tmp/SYNTHETIC-scratch", "true"]
env = { XDG_DATA_HOME = "/tmp/SYNTHETIC-case-data" }
expect_output = []
"#;
    fixture.write(cases, text);
    fixture.commit("a case with temporary folders");
    let (_, report) = doctor(&fixture, &[]);
    assert!(of_kind(&report, "leak").is_empty(), "{report:#}");

    fixture.write(
        cases,
        &text.replace(
            "expect_output = []",
            "expect_output = []\n# from /Users/SYNTHETIC-person/app",
        ),
    );
    let story = ".chough/archive/sessions/2026-01-01-old.md";
    fixture.write(
        story,
        "---\nkind: session\nid: 2026-01-01-old\n---\n# Old\n\nWrote /tmp/SYNTHETIC-out.\n",
    );
    fixture.commit("a home path in the case file and a temporary path in a story");
    let (code, report) = doctor(&fixture, &[]);
    assert_eq!(code, 1, "{report:#}");
    let leaks = of_kind(&report, "leak");
    assert_eq!(leaks.len(), 2, "{report:#}");
    let case_leak = leaks
        .iter()
        .find(|leak| leak["target"] == cases)
        .expect("the case file");
    assert_eq!(case_leak["match"], "home-path", "{report:#}");
    assert_eq!(case_leak["line"], 22, "{report:#}");
    let story_leak = leaks
        .iter()
        .find(|leak| leak["target"] == story)
        .expect("the story");
    assert_eq!(story_leak["match"], "system-path", "{report:#}");
}

/// REQ-history-012 `timeline_rewritten`: a hand-edited earlier Timeline entry is a
/// finding naming that entry; it has no fix, so `--fix` leaves the session unchanged.
#[test]
fn doctor_reports_a_rewritten_timeline_entry_and_fixes_nothing() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.ok(&[
        "stage",
        "enter",
        "--json",
        "librarian",
        "--reason",
        "SYNTHETIC side trip",
    ]);
    fixture.ok(&["stage", "return", "--json"]);
    fixture.commit("the side trip's entries");
    let file = fixture.session_file();
    let text = fixture.read(&file);
    // The side trip's entry, after the session's start entry (REQ-history-002).
    let first = common::timeline(&text)
        .into_iter()
        .find(|entry| entry.contains("SYNTHETIC side trip"))
        .unwrap_or_else(|| panic!("no side trip entry: {text}"));
    let id = first
        .rsplit_once('^')
        .map(|(_, anchor)| anchor.trim().to_string())
        .unwrap_or_default();
    let edited = text.replacen("SYNTHETIC side trip", "SYNTHETIC rewritten reason", 1);
    assert_ne!(edited, text);
    fixture.write(&file, &edited);
    let (code, report) = doctor(&fixture, &[]);
    assert_eq!(code, 1, "{report:#}");
    let found = of_kind(&report, "timeline_rewritten");
    assert_eq!(found.len(), 1, "{report:#}");
    assert_eq!(found[0]["target"], file);
    assert_eq!(found[0]["entries"], serde_json::json!([id]), "{report:#}");
    let (_, fixed) = doctor(&fixture, &["--fix"]);
    assert_eq!(
        of_kind(&fixed, "timeline_rewritten")[0]["status"],
        "skipped"
    );
    assert_eq!(fixture.read(&file), edited);

    // Appending is not rewriting.
    fixture.write(&file, &text);
    fixture.ok(&[
        "stage",
        "enter",
        "--json",
        "librarian",
        "--reason",
        "SYNTHETIC again",
    ]);
    let (_, report) = doctor(&fixture, &[]);
    assert!(
        of_kind(&report, "timeline_rewritten").is_empty(),
        "{report:#}"
    );
}

/// REQ-cli-093 (#584): a rewritten Timeline is reported in a subdirectory too, where
/// it was passed without a word.
#[test]
fn doctor_reports_a_rewritten_timeline_in_a_subdirectory() {
    common::in_a_subdirectory(doctor_reports_a_rewritten_timeline_entry_and_fixes_nothing);
}

/// A bug record named `id` holding `aliases`.
fn bug_record(id: &str, aliases: &str) -> String {
    format!(
        "---\nkind: bug\nid: {id}\naliases: [{aliases}]\ntitle: SYNTHETIC bug {id}\nstatus: open\n---\n# SYNTHETIC bug\n"
    )
}

/// REQ-history-012 `alias_conflict`: an alias two bugs hold is a finding naming both;
/// it has no fix, so `--fix` leaves both unchanged.
#[test]
fn doctor_reports_an_alias_held_by_two_bugs_and_fixes_nothing() {
    let fixture = Fixture::new();
    fixture.init();
    let one = ".chough/bugs/2026-01-01-one.md";
    let two = ".chough/bugs/2026-01-02-two.md";
    fixture.write(one, &bug_record("2026-01-01-one", "BUG-0007"));
    fixture.write(two, &bug_record("2026-01-02-two", "BUG-0007, BUG-0008"));
    let before = snapshot(&fixture);
    let (code, report) = doctor(&fixture, &[]);
    assert_eq!(code, 1, "{report:#}");
    let found = of_kind(&report, "alias_conflict");
    assert_eq!(found.len(), 1, "{report:#}");
    assert_eq!(found[0]["target"], "BUG-0007");
    assert_eq!(found[0]["records"], serde_json::json!([one, two]));
    let (_, fixed) = doctor(&fixture, &["--fix"]);
    assert_eq!(of_kind(&fixed, "alias_conflict")[0]["status"], "skipped");
    let mut after = snapshot(&fixture);
    after.retain(|path, _| !path.starts_with(".chough/local/"));
    let mut before = before;
    before.retain(|path, _| !path.starts_with(".chough/local/"));
    assert_eq!(after, before);
}

/// REQ-history-012 `oversize`: a committed bug over its bound and a screenshot over its
/// bound are findings with the size and the bound, which the verify lane's `leaks` step
/// fails on (#215); they have no fix.
#[test]
fn doctor_reports_oversized_committed_records_and_the_leaks_step_fails() {
    let fixture = Fixture::new();
    fixture.init();
    let id = fixture.active_id();
    let bug = ".chough/bugs/2026-01-01-big.md";
    fixture.write(
        bug,
        &format!(
            "{}{}\n",
            bug_record("2026-01-01-big", ""),
            "x".repeat(70_000)
        ),
    );
    let shot = format!(".chough/sessions/{id}/evidence/2026-01-01-shot.png");
    fixture.write(&shot, &"p".repeat(600_000));
    fixture.commit("oversized records");
    let (code, report) = doctor(&fixture, &["--leaks"]);
    assert_eq!(code, 1, "{report:#}");
    let mut found: Vec<(String, u64, u64)> = of_kind(&report, "oversize")
        .iter()
        .map(|finding| {
            (
                finding["target"].as_str().unwrap_or_default().to_string(),
                finding["bytes"].as_u64().unwrap_or_default(),
                finding["bound"].as_u64().unwrap_or_default(),
            )
        })
        .collect();
    found.sort();
    let bug_bytes = fixture.read(bug).len() as u64;
    assert_eq!(
        found,
        vec![
            (bug.to_string(), bug_bytes, 65_536),
            (shot.clone(), 600_000, 524_288),
        ],
        "{report:#}"
    );
    let (_, fixed) = doctor(&fixture, &["--fix"]);
    assert!(
        of_kind(&fixed, "oversize")
            .iter()
            .all(|finding| finding["status"] == "skipped"),
        "{fixed:#}"
    );
    assert_eq!(fixture.read(&shot).len(), 600_000);
}

/// The value of a Git config key in the fixture's repository, or "" when it is unset.
fn git_config(fixture: &Fixture, key: &str) -> String {
    let output = std::process::Command::new("git")
        .current_dir(fixture.root())
        .args(["config", "--local", "--get", key])
        .output()
        .unwrap();
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

/// REQ-cli-047, REQ-history-012 (BUG-a-project-as-chough-init-leaves-it-conflicts-on-knowledge-index-md-and-4390e553d9921f2d81c48108):
/// a clone without Chough's merge drivers, as a fresh clone is, gets one `merge_drivers`
/// finding naming `chough doctor --fix`, which sets them in the local Git config. A
/// missing attribute line is named too, and `--fix` never writes `.gitattributes`.
#[test]
fn doctor_reports_missing_merge_drivers_and_fix_sets_them() {
    let fixture = Fixture::new();
    fixture.git(&["init"]);
    fixture.init();
    fixture.commit("init");
    // Unset both drivers, as a fresh clone has them; the exit code is not the point.
    for name in ["chough-bug", "chough-generated"] {
        std::process::Command::new("git")
            .current_dir(fixture.root())
            .args([
                "config",
                "--local",
                "--unset",
                &format!("merge.{name}.driver"),
            ])
            .output()
            .unwrap();
    }
    let merge = |report: &Value| -> Vec<Value> {
        report["findings"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|finding| finding["kind"] == "merge_drivers")
            .cloned()
            .collect()
    };
    let (code, report) = doctor(&fixture, &[]);
    assert_eq!(code, 1, "{report:#}");
    let found = merge(&report);
    assert_eq!(found.len(), 1, "{report:#}");
    assert_eq!(found[0]["status"], "found", "{report:#}");
    assert_eq!(
        found[0]["missing_drivers"],
        serde_json::json!(["chough-bug", "chough-generated"]),
        "{report:#}"
    );
    assert_eq!(
        found[0]["missing_lines"],
        serde_json::json!([]),
        "{report:#}"
    );
    assert!(
        found[0]["fix"]
            .as_str()
            .unwrap_or_default()
            .contains("chough doctor --fix"),
        "{report:#}"
    );
    assert_eq!(git_config(&fixture, "merge.chough-bug.driver"), "");

    let (code, report) = doctor(&fixture, &["--fix"]);
    assert_eq!(code, 0, "{report:#}");
    assert_eq!(merge(&report)[0]["status"], "fixed", "{report:#}");
    assert_eq!(
        git_config(&fixture, "merge.chough-bug.driver"),
        "chough bug merge %O %A %B"
    );
    assert_eq!(
        git_config(&fixture, "merge.chough-generated.driver"),
        "chough library merge %O %A %B"
    );
    let (code, report) = doctor(&fixture, &[]);
    assert_eq!(code, 0, "{report:#}");
    assert!(merge(&report).is_empty(), "{report:#}");

    // A missing attribute line is named, and --fix leaves .gitattributes as it is.
    let attributes = fixture
        .read(".gitattributes")
        .replace("knowledge/journal/feed.xml merge=chough-generated\n", "");
    fixture.write(".gitattributes", &attributes);
    let (code, report) = doctor(&fixture, &["--fix"]);
    assert_eq!(code, 1, "{report:#}");
    let found = merge(&report);
    assert_eq!(found.len(), 1, "{report:#}");
    assert_eq!(found[0]["status"], "skipped", "{report:#}");
    assert_eq!(
        found[0]["missing_lines"],
        serde_json::json!(["knowledge/journal/feed.xml merge=chough-generated"]),
        "{report:#}"
    );
    assert!(
        found[0]["fix"]
            .as_str()
            .unwrap_or_default()
            .contains("chough init"),
        "{report:#}"
    );
    assert_eq!(fixture.read(".gitattributes"), attributes);
}

/// REQ-history-012, TC-history-doctor-reports-an-unreadable-record (R9): a committed
/// Chough record its reader refuses, here an evidence entry whose front matter holds a
/// bare `- -c` block item, makes `status` refuse the project; doctor reports it as
/// `unreadable` with the file and the reader's reason, has no fix for it, and exits 1.
#[test]
fn doctor_reports_a_committed_record_its_reader_refuses() {
    let fixture = Fixture::new();
    fixture.stubs();
    fixture.init();
    fixture.commit("fixture");
    fixture.ok(&[
        "evidence",
        "add",
        "--criterion",
        "LIFE-1",
        "--requirement",
        "REQ-cli-001",
        "--contract",
        "specs/cli/cli.spec.md",
        "--kind",
        "human-observation",
        "--outcome",
        "passed",
        "--environment",
        "local",
        "--summary",
        "SYNTHETIC entry",
    ]);
    let session = fixture.active_id();
    let dir = format!(".chough/sessions/{session}/evidence");
    let name = std::fs::read_dir(fixture.root().join(&dir))
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .find(|name| name.ends_with(".md"))
        .unwrap();
    let entry = format!("{dir}/{name}");
    let text = fixture.read(&entry);
    let broken = text.replacen("\n---\n", "\ncommand:\n  - sh\n  - -c\n---\n", 1);
    assert_ne!(broken, text);
    fixture.write(&entry, &broken);
    fixture.commit("an entry its reader refuses");
    assert!(!fixture.run(&["status"]).status.success());
    let (code, report) = doctor(&fixture, &[]);
    assert_eq!(code, 1, "{report:#}");
    let found = of_kind(&report, "unreadable");
    assert_eq!(found.len(), 1, "{report:#}");
    assert_eq!(found[0]["target"], entry.as_str(), "{report:#}");
    assert!(
        found[0]["error"]
            .as_str()
            .is_some_and(|error| error.contains(&entry) && error.contains("nested list")),
        "{report:#}"
    );
    let (_, fixed) = doctor(&fixture, &["--fix"]);
    assert!(
        of_kind(&fixed, "unreadable")
            .iter()
            .all(|finding| finding["status"] == "skipped"),
        "{fixed:#}"
    );
    assert_eq!(fixture.read(&entry), broken);
}

/// REQ-history-012, REQ-history-002, TC-history-an-archived-story-is-no-rewritten-timeline
/// (H1): a session archived since HEAD is compared with its story, whose Timeline ends
/// with the `Closed <date>: <outcome>.` line; that line is not part of the last entry, so
/// doctor reports no `timeline_rewritten`.
#[test]
fn a_session_archived_since_head_is_not_a_rewritten_timeline() {
    let fixture = Fixture::new();
    fixture.ok(&["session", "new", "alpha", "--objective", "Ship alpha"]);
    let id = fixture.id_of("alpha");
    // The move into done writes the story and keeps the uncommitted folder; both are
    // then committed, and `doctor --fix` removes the folder, leaving the story to compare
    // with HEAD's session.md, whose Timeline holds the same entries.
    while !fixture.is_archived("alpha") {
        fixture.ok(&["stage", "advance", "--json"]);
    }
    fixture.commit("the story and the kept folder");
    doctor(&fixture, &["--fix"]);
    assert!(!fixture.exists(&format!(".chough/sessions/{id}/session.md")));
    let (_, report) = doctor(&fixture, &[]);
    assert!(
        of_kind(&report, "timeline_rewritten").is_empty(),
        "{report:#}"
    );
}

/// REQ-history-012, F13 of the second fresh-eyes round: with both merge drivers set and a
/// `chough` first on `PATH` that reports an older version, doctor reports one
/// `merge_driver_outdated` finding naming both versions and the install command, has no
/// fix for it, and exits 1; with the same version, or with no driver set, it reports none.
#[cfg(unix)]
#[test]
fn doctor_reports_merge_drivers_that_would_run_an_older_chough() {
    let fixture = Fixture::new();
    fixture.git(&["init"]);
    fixture.init();
    fixture.commit("init");
    let running = env!("CARGO_PKG_VERSION");
    let on_path = |version: &str| {
        fixture.write(
            "bin/chough",
            &format!("#!/bin/sh\necho 'chough {version}'\n"),
        );
        fixture.executable("bin/chough");
    };
    let outdated = |report: &Value| -> Vec<Value> {
        report["findings"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|finding| finding["kind"] == "merge_driver_outdated")
            .cloned()
            .collect()
    };
    on_path("0.5.0");
    let (code, report) = doctor(&fixture, &[]);
    assert_eq!(code, 1, "{report:#}");
    let found = outdated(&report);
    assert_eq!(found.len(), 1, "{report:#}");
    let named = found[0].to_string();
    for part in ["0.5.0", running, "cargo install chough --locked"] {
        assert!(named.contains(part), "{part:?} is not named: {report:#}");
    }
    let (code, report) = doctor(&fixture, &["--fix"]);
    assert_eq!(code, 1, "{report:#}");
    assert_eq!(outdated(&report)[0]["status"], "skipped", "{report:#}");

    on_path(running);
    let (code, report) = doctor(&fixture, &[]);
    assert!(outdated(&report).is_empty(), "{report:#}");
    assert_eq!(code, 0, "{report:#}");

    on_path("0.5.0");
    for name in ["chough-bug", "chough-generated"] {
        fixture.git(&[
            "config",
            "--local",
            "--unset",
            &format!("merge.{name}.driver"),
        ]);
    }
    let (_, report) = doctor(&fixture, &[]);
    assert!(outdated(&report).is_empty(), "{report:#}");
}

/// REQ-records-014 (#251, #279), TC-cli-whole-repository-specsync-gets-the-narrowing-advice:
/// while SpecSync's `source_dirs` or `meaningful_paths` covers the whole repository,
/// SpecSync refuses the record folders in `verification_ignored_paths` as overlapping, so
/// `chough init` and `chough doctor` advise narrowing to the code folders first and say
/// why, the skill bundle counted as uncovered source among it; once both are narrowed the
/// advice is the list again. Neither file is ever written.
#[test]
fn a_whole_repository_specsync_gets_the_narrowing_advice() {
    let fixture = Fixture::new();
    fixture.stubs();
    let config = "specs_dir = \"specs\"\nsource_dirs = [\".\"]\n";
    fixture.write(".specsync/config.toml", config);
    let init = fixture.ok(&[
        "init",
        "--objective",
        "SYNTHETIC objective",
        "--intent-scope",
        "LIFE",
    ]);
    let advice = init["records_in_verification"].as_str().unwrap_or_default();
    assert!(
        advice
            .contains("source_dirs = [\".\"] in .specsync/config.toml covers the whole repository")
            && advice.contains("refuses a verification_ignored_paths entry")
            && advice.contains("skill bundle")
            && advice.contains("for example [\"src\"]")
            && !advice.contains("then list"),
        "{init:#}"
    );
    // No policy: the doctor finding is the policy's, so there is none.
    let (_, report) = doctor(&fixture, &[]);
    assert!(exclusions_finding(&report).is_none(), "{report:#}");

    let whole = "{\n  \"version\": 2,\n  \"enabled\": true,\n  \"meaningful_paths\": [\".\"],\n  \"verification_ignored_paths\": []\n}\n";
    fixture.write(".specsync/sdd.json", whole);
    let (code, report) = doctor(&fixture, &["--fix"]);
    assert_eq!(code, 1, "{report:#}");
    let finding = exclusions_finding(&report).expect("a records_in_verification finding");
    assert!(
        finding["fix"]
            .as_str()
            .is_some_and(|fix| fix.starts_with("narrow SpecSync's whole-repository source_dirs")),
        "{finding:#}"
    );
    let advice = finding["advice"].as_str().unwrap_or_default();
    assert!(
        advice.contains("and \".\" in meaningful_paths in .specsync/sdd.json cover the whole repository")
            && advice.contains("then list .chough/sessions/, .chough/archive/, .chough/bugs/ in verification_ignored_paths"),
        "{finding:#}"
    );
    assert_eq!(fixture.read(".specsync/config.toml"), config);
    assert_eq!(fixture.read(".specsync/sdd.json"), whole);

    fixture.write(
        ".specsync/config.toml",
        "specs_dir = \"specs\"\nsource_dirs = [\"src\"]\n",
    );
    fixture.write(".specsync/sdd.json", &policy(&[]));
    let (_, report) = doctor(&fixture, &[]);
    let finding = exclusions_finding(&report).expect("a records_in_verification finding");
    assert!(
        finding["fix"]
            .as_str()
            .is_some_and(|fix| fix.starts_with("add ")),
        "{finding:#}"
    );
    assert!(
        !finding["advice"]
            .as_str()
            .unwrap_or_default()
            .contains("whole repository"),
        "{finding:#}"
    );
}

/// REQ-records-006, REQ-history-012 (#250, the tester's finding on #345): the reason a
/// stale gate is withdrawn with is a written value. One that holds a credential is
/// refused with nothing written, as `session close --reason` refuses it; with
/// `--redact` it is written redacted, in the story and in doctor's JSON, never raw.
#[cfg(unix)]
#[test]
fn a_stale_gate_reason_that_leaks_is_refused_or_redacted() {
    let fixture = Fixture::new();
    fixture.ok(&["session", "new", "alpha", "--objective", "Ship alpha"]);
    fixture.ok(&[
        "checkpoint",
        "--awaiting-human",
        "Native approval of ch-alpha",
    ]);
    finalized_change(&fixture, "alpha", "ch-alpha");
    no_native_reads(&fixture);
    let token = concat!("ghp_", "abcdefghijklmnopqrstuvwxyz0123456789");
    let reason = format!("SYNTHETIC superseded, token {token}");
    let before = fixture.read(&fixture.session_file_of("alpha"));

    let refused = fixture.run(&["doctor", "--fix", "--reason", &reason]);
    assert!(!refused.status.success());
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&refused.stdout),
        String::from_utf8_lossy(&refused.stderr)
    );
    assert!(said.contains("refused:leak"), "{said}");
    assert!(!said.contains(token), "{said}");
    assert_eq!(fixture.read(&fixture.session_file_of("alpha")), before);
    assert!(!fixture.exists(".chough/archive/sessions"));

    let (code, fixed) = doctor(&fixture, &["--fix", "--redact", "--reason", &reason]);
    assert_eq!(code, 0, "{fixed:#}");
    let story = fixture.read(&format!(
        ".chough/archive/sessions/{}.md",
        fixture.id_of("alpha")
    ));
    assert!(!story.contains(token), "{story}");
    assert!(
        story.contains("  - withdrawn: SYNTHETIC superseded, token <redacted:"),
        "{story}"
    );
    assert!(!fixed.to_string().contains(token), "{fixed:#}");
}

/// REQ-records-001, REQ-cli-055 (#265), TC-records-doctor-reports-conflict-markers-in-records:
/// a committed record whose body holds a conflict gives one `conflict_markers` finding per
/// marker line, naming the file, the line and the marker, and `--fix` skips them. Since
/// #339 a committed case definition gives them too, while `.chough/README.md`, which is
/// not a record, gives none, and a heading underline outside a conflict is not one.
#[test]
fn doctor_reports_conflict_markers_in_committed_records_only() {
    let fixture = Fixture::new();
    fixture.init();
    let story = ".chough/archive/sessions/2026-01-01-old.md";
    fixture.write(
        story,
        "---\nkind: session\nid: 2026-01-01-old\n---\n# Old\n\nHeading\n=======\n\n<<<<<<< HEAD\nours\n=======\ntheirs\n>>>>>>> branch\n",
    );
    let cases = ".chough/cases/old.cases.toml";
    fixture.write(
        cases,
        "# <<<<<<< HEAD\n<<<<<<< HEAD\n=======\n>>>>>>> branch\n",
    );
    let readme = fixture.read(".chough/README.md");
    fixture.write(
        ".chough/README.md",
        &format!("{readme}\n<<<<<<< HEAD\n=======\n>>>>>>> branch\n"),
    );
    fixture.commit("an old story and two files that are not records");
    let (code, report) = doctor(&fixture, &[]);
    assert_eq!(code, 1, "{report:#}");
    let found = of_kind(&report, "conflict_markers");
    let named: Vec<(String, u64, String)> = found
        .iter()
        .map(|finding| {
            (
                finding["target"].as_str().unwrap().to_string(),
                finding["line"].as_u64().unwrap(),
                finding["marker"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert_eq!(
        named,
        [
            (story.to_string(), 10, "<<<<<<<".to_string()),
            (story.to_string(), 12, "=======".to_string()),
            (story.to_string(), 14, ">>>>>>>".to_string()),
            (cases.to_string(), 2, "<<<<<<<".to_string()),
            (cases.to_string(), 3, "=======".to_string()),
            (cases.to_string(), 4, ">>>>>>>".to_string()),
        ],
        "{report:#}"
    );
    let (_, fixed) = doctor(&fixture, &["--fix"]);
    for finding in of_kind(&fixed, "conflict_markers") {
        assert_eq!(finding["status"], "skipped", "{fixed:#}");
    }
}

/// REQ-records-001, REQ-cli-055 (#339), TC-records-doctor-warns-of-a-lone-conflict-separator:
/// a lone `=======` outside any conflict, in a committed record or case definition, is a
/// `possible_conflict_separator` finding naming the line, "possible leftover conflict
/// separator at line N". It is advisory, a warning only, so doctor's exit status is what
/// it was without it; a `=======` inside a code fence gives none.
#[test]
fn doctor_warns_of_a_lone_conflict_separator_without_failing() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.commit("a session");
    let (before, report) = doctor(&fixture, &[]);
    assert!(
        of_kind(&report, "possible_conflict_separator").is_empty(),
        "{report:#}"
    );
    let file = fixture.session_file();
    let text = fixture.read(&file).replacen(
        "## Goal\n\nShip a focused change\n",
        "## Goal\n\nShip a focused change\n=======\nShip beta\n\n```\n=======\n```\n",
        1,
    );
    let line = text.lines().position(|line| line == "=======").unwrap() + 1;
    fixture.write(&file, &text);
    fixture.commit("a lone separator in the Goal");
    let (after, report) = doctor(&fixture, &[]);
    let found = of_kind(&report, "possible_conflict_separator");
    assert_eq!(found.len(), 1, "{report:#}");
    assert_eq!(found[0]["target"], file);
    assert_eq!(found[0]["line"], line);
    assert_eq!(found[0]["advisory"], true);
    assert_eq!(
        found[0]["warning"],
        format!("possible leftover conflict separator at line {line}")
    );
    assert!(
        of_kind(&report, "conflict_markers").is_empty(),
        "{report:#}"
    );
    assert_eq!(
        after, before,
        "an advisory finding changed doctor's exit: {report:#}"
    );
}

/// REQ-records-001, REQ-cli-055 (#339), TC-records-a-conflict-in-chough-s-own-sections-is-a-marker:
/// a code fence hides no conflict in a section Chough writes itself, an archived story's
/// `## Timeline` or its fenced `## Receipts` block, so a real conflict there is a
/// `conflict_markers` finding for each marker line, while a fenced example in the Goal
/// stays exempt.
#[test]
fn doctor_reports_a_conflict_inside_chough_s_own_fenced_sections() {
    let fixture = Fixture::new();
    fixture.init();
    let story = ".chough/archive/sessions/2026-01-01-old.md";
    let text = "---\nkind: session\nid: 2026-01-01-old\n---\n# Old\n\n## Goal\n\n```\n<<<<<<< HEAD\n```\n\n## Timeline\n\n```\n<<<<<<< HEAD\n- one\n=======\n- two\n>>>>>>> branch\n```\n\n## Receipts\n\n```yaml\nreceipts:\n<<<<<<< HEAD\n  - claim: ours\n=======\n  - claim: theirs\n>>>>>>> branch\n```\n";
    fixture.write(story, text);
    fixture.commit("an old story conflicted in Chough's own sections");
    let timeline = text.lines().position(|line| line == "## Timeline").unwrap();
    let expected: Vec<u64> = text
        .lines()
        .enumerate()
        .filter(|(index, line)| {
            *index > timeline
                && (line.starts_with("<<<<<<<")
                    || line.starts_with(">>>>>>>")
                    || *line == "=======")
        })
        .map(|(index, _)| index as u64 + 1)
        .collect();
    assert_eq!(expected.len(), 6);
    let (code, report) = doctor(&fixture, &[]);
    assert_eq!(code, 1, "{report:#}");
    let lines: Vec<u64> = of_kind(&report, "conflict_markers")
        .iter()
        .filter(|finding| finding["target"] == story)
        .map(|finding| finding["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, expected, "{report:#}");
}

/// REQ-records-001, REQ-cli-055 (#339, swarm finding 62-F1),
/// TC-records-doctor-warns-of-a-conflict-inside-a-code-fence: a real Git conflict left
/// inside a fenced block of a committed session cannot be told from a quoted one, so each
/// of its marker lines is an advisory `possible_fenced_conflict` finding, "possible
/// conflict markers inside a code fence at line N". Doctor's exit status is what it was
/// without it, and the next write is not refused.
#[test]
fn doctor_warns_of_a_conflict_inside_a_code_fence() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.commit("a session");
    let (before, _) = doctor(&fixture, &[]);
    let file = fixture.session_file();
    let text = fixture.read(&file).replacen(
        "## Goal\n\nShip a focused change\n",
        "## Goal\n\nShip a focused change\n\n```text\n<<<<<<< HEAD\nport = 7070\n=======\nport = 9090\n>>>>>>> c1\n```\n",
        1,
    );
    let lines: Vec<u64> = text
        .lines()
        .enumerate()
        .filter(|(_, line)| {
            line.starts_with("<<<<<<<") || line.starts_with(">>>>>>>") || *line == "======="
        })
        .map(|(index, _)| index as u64 + 1)
        .collect();
    assert_eq!(lines.len(), 3);
    fixture.write(&file, &text);
    fixture.commit("a conflict left inside a code fence");
    let (after, report) = doctor(&fixture, &[]);
    let found = of_kind(&report, "possible_fenced_conflict");
    let named: Vec<u64> = found
        .iter()
        .map(|finding| finding["line"].as_u64().unwrap())
        .collect();
    assert_eq!(named, lines, "{report:#}");
    for finding in &found {
        assert_eq!(finding["target"], file);
        assert_eq!(finding["advisory"], true);
        assert_eq!(
            finding["warning"],
            format!(
                "possible conflict markers inside a code fence at line {}",
                finding["line"]
            )
        );
    }
    assert!(
        of_kind(&report, "conflict_markers").is_empty(),
        "{report:#}"
    );
    assert_eq!(
        after, before,
        "an advisory finding changed doctor's exit: {report:#}"
    );
    fixture.ok(&["checkpoint", "--decision", "decided: SYNTHETIC kept"]);
}

/// REQ-records-014 (#354): when the code SpecSync specifies sits at the repository root,
/// as in NFTMix, there is no folder to narrow `source_dirs` to. `chough init` and `chough
/// doctor` advise adding the skill bundle's and Chough's folders to `exclude_dirs`,
/// which keeps them out of coverage (#279), and say the ignored list needs the code moved
/// into a folder or SpecSync's fix, CorvidLabs/spec-sync#1083. Once those folders are
/// excluded, only the list's part is left. Neither file is ever written.
#[test]
fn root_level_code_gets_the_exclude_advice_instead_of_narrowing() {
    let fixture = Fixture::new();
    fixture.stubs();
    let config = "specs_dir = \"specs\"\nsource_dirs = [\".\"]\nexclude_dirs = []\n";
    fixture.write(".specsync/config.toml", config);
    fixture.write(
        "specs/app/app.spec.md",
        "---\nmodule: app\nfiles:\n  - generate.py\n  - config.yaml\n---\n\n# App\n",
    );
    fixture.write(".specsync/sdd.json", &policy(&[]));
    let init = fixture.ok(&[
        "init",
        "--objective",
        "SYNTHETIC objective",
        "--intent-scope",
        "LIFE",
    ]);
    let advice = init["records_in_verification"].as_str().unwrap_or_default();
    assert!(
        advice.contains("sits at its root (for example config.yaml)")
            && advice.contains("no code folder to narrow source_dirs to")
            && advice.contains(".chough")
            && advice.contains("to exclude_dirs in .specsync/config.toml")
            && advice.contains("needs the code moved into a folder")
            && advice.contains("CorvidLabs/spec-sync#1083")
            && !advice.contains("for example [\"src\"]"),
        "{init:#}"
    );
    let (code, report) = doctor(&fixture, &[]);
    assert_eq!(code, 1, "{report:#}");
    let finding = exclusions_finding(&report).expect("a records_in_verification finding");
    assert!(
        finding["fix"].as_str().is_some_and(
            |fix| fix.contains("exclude_dirs") && fix.contains("CorvidLabs/spec-sync#1083")
        ),
        "{finding:#}"
    );
    assert_eq!(finding["root_code"], "config.yaml", "{finding:#}");

    let excluded = finding["unexcluded"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let names: Vec<String> = excluded
        .iter()
        .filter_map(|dir| dir.as_str().map(|dir| format!("\"{dir}\"")))
        .collect();
    let narrowed_config = format!(
        "specs_dir = \"specs\"\nsource_dirs = [\".\"]\nexclude_dirs = [{}]\n",
        names.join(", ")
    );
    fixture.write(".specsync/config.toml", &narrowed_config);
    let (_, report) = doctor(&fixture, &[]);
    let advice = exclusions_finding(&report).expect("a finding")["advice"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(!advice.contains("to exclude_dirs"), "{advice}");
    assert!(advice.contains("CorvidLabs/spec-sync#1083"), "{advice}");
    assert_eq!(fixture.read(".specsync/config.toml"), narrowed_config);
}

/// #357: a root file SpecSync covers is found in every `files:` style it accepts: a
/// `./` prefix, a flow list on the `files:` line, and a CRLF spec file — not only the
/// bare block-style entry Chough used to read.
#[test]
fn root_code_is_found_in_every_files_style_specsync_accepts() {
    for (name, spec) in [
        (
            "dot_prefix",
            "---\nmodule: app\nfiles:\n  - ./generate.py\n---\n\n# App\n",
        ),
        (
            "flow_list",
            "---\nmodule: app\nfiles: [\"generate.py\", helper.py]\n---\n\n# App\n",
        ),
        (
            "crlf",
            "---\r\nmodule: app\r\nfiles:\r\n  - generate.py\r\n---\r\n\r\n# App\r\n",
        ),
    ] {
        let fixture = Fixture::new();
        fixture.stubs();
        fixture.write(
            ".specsync/config.toml",
            "specs_dir = \"specs\"\nsource_dirs = [\".\"]\nexclude_dirs = []\n",
        );
        fixture.write("specs/app/app.spec.md", spec);
        fixture.write(".specsync/sdd.json", &policy(&[]));
        let init = fixture.ok(&[
            "init",
            "--objective",
            "SYNTHETIC objective",
            "--intent-scope",
            "LIFE",
        ]);
        let advice = init["records_in_verification"].as_str().unwrap_or_default();
        assert!(
            advice.contains("sits at its root (for example generate.py)"),
            "{name}: {init:#}"
        );
        let (_, report) = doctor(&fixture, &[]);
        let finding = exclusions_finding(&report)
            .unwrap_or_else(|| panic!("{name}: no records_in_verification finding: {report:#}"));
        assert_eq!(finding["root_code"], "generate.py", "{name}: {finding:#}");
    }
}

/// REQ-records-001, REQ-cli-055 (#365), TC-records-a-conflict-marker-is-named-by-its-seven-characters:
/// a conflict whose marker lines name a branch, or a rebase's commit subject, that holds
/// a token is reported by doctor as `conflict_markers` and `possible_fenced_conflict`
/// findings whose `marker` is only `<<<<<<<`, `=======` or `>>>>>>>`, and the refused
/// write names only the marker too: no output holds the branch or the subject.
#[test]
fn a_conflict_marker_is_named_by_its_seven_characters() {
    let fixture = Fixture::new();
    fixture.init();
    let branch = concat!("fix-ghp_", "abcdefghij0123456789", "abcdefghij0123");
    let subject = concat!("1a2b3c4 (rotate ", "sk-", "SYNTHETICabcdefghij0123456789)");
    let story = ".chough/archive/sessions/2026-01-01-old.md";
    let conflict = format!(
        "<<<<<<< HEAD\nours\n=======\ntheirs\n>>>>>>> {branch}\n\n```text\n<<<<<<< HEAD\nquoted\n=======\nquoted\n>>>>>>> {subject}\n```\n"
    );
    fixture.write(
        story,
        &format!("---\nkind: session\nid: 2026-01-01-old\n---\n# Old\n\n## Goal\n\n{conflict}"),
    );
    fixture.commit("an old story with a conflict naming a branch");
    let output = fixture.run(&["doctor"]);
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!said.contains("ghp_"), "doctor printed the branch: {said}");
    assert!(
        !said.contains("rotate"),
        "doctor printed the subject: {said}"
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let markers: Vec<String> = report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|finding| finding["target"] == story)
        .filter_map(|finding| finding["marker"].as_str().map(str::to_string))
        .collect();
    assert_eq!(
        markers,
        [
            "<<<<<<<", "=======", ">>>>>>>", "<<<<<<<", "=======", ">>>>>>>"
        ],
        "{report:#}"
    );

    let file = fixture.session_file();
    let text = fixture.read(&file).replacen(
        "## Goal\n\nShip a focused change\n",
        &format!("## Goal\n\n<<<<<<< {branch}\nShip it\n=======\nShip that\n>>>>>>> HEAD\n"),
        1,
    );
    fixture.write(&file, &text);
    let refused = fixture.fails(&["checkpoint", "--decision", "never written"]);
    assert!(refused.contains("refused:conflict-markers"), "{refused}");
    assert!(refused.contains("`<<<<<<<`"), "{refused}");
    assert!(
        !refused.contains("ghp_"),
        "the refusal printed the branch: {refused}"
    );
}

/// REQ-records-001, REQ-history-012 (#374), TC-records-a-front-matter-conflict-is-named:
/// a committed session whose front matter holds a Git conflict, as two branches that
/// each set `--objective` leave after a merge, gives a `conflict_markers` finding for
/// each marker line, and its `unreadable` finding names resolving the conflict, not
/// `chough session shelve`.
#[test]
fn a_front_matter_conflict_is_named_and_resolved_not_shelved() {
    let fixture = Fixture::new();
    fixture.init();
    let file = fixture.session_file();
    let text = fixture.read(&file);
    let line = text
        .lines()
        .find(|line| line.starts_with("objective: "))
        .unwrap()
        .to_string();
    let conflicted = text.replacen(
        &format!("{line}\n"),
        "<<<<<<< HEAD\nobjective: Ship it our way\n=======\nobjective: Ship it their way\n>>>>>>> other\n",
        1,
    );
    assert_ne!(conflicted, text);
    fixture.write(&file, &conflicted);
    fixture.commit("a merged front matter conflict");
    let expected: Vec<u64> = conflicted
        .lines()
        .enumerate()
        .filter(|(_, line)| {
            line.starts_with("<<<<<<<") || line.starts_with(">>>>>>>") || *line == "======="
        })
        .map(|(index, _)| index as u64 + 1)
        .collect();
    let (_, report) = doctor(&fixture, &[]);
    let lines: Vec<u64> = of_kind(&report, "conflict_markers")
        .iter()
        .filter(|finding| finding["target"] == file)
        .map(|finding| finding["line"].as_u64().unwrap())
        .collect();
    assert_eq!(lines, expected, "{report:#}");
    let unreadable = of_kind(&report, "unreadable");
    let finding = unreadable
        .iter()
        .find(|finding| finding["target"] == file)
        .unwrap_or_else(|| panic!("{report:#}"));
    let fix = finding["fix"].as_str().unwrap_or_default();
    assert!(fix.contains("resolve the Git conflict"), "{finding:#}");
    assert!(!fix.contains("shelve"), "{finding:#}");
}

/// REQ-history-012 (#374), TC-history-a-redacted-timeline-entry-is-not-rewritten: after
/// `doctor --fix --redact` redacts a leak in a committed Timeline entry, the next run
/// reports no `timeline_rewritten`, since the entry equals HEAD's redacted again; a hand
/// edit that writes `<redacted:token>` over ordinary words of another entry still is.
#[test]
fn a_redacted_timeline_entry_is_not_rewritten_but_a_hand_edit_is() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.ok(&["stage", "advance", "--json"]);
    fixture.ok(&["stage", "advance", "--json"]);
    let file = fixture.session_file();
    let text = fixture.read(&file);
    let entries: Vec<String> = text
        .lines()
        .filter(|line| line.starts_with("- 20") && line.contains(" · "))
        .map(str::to_string)
        .collect();
    assert!(entries.len() >= 2, "{text}");
    // An older Chough let a home path into the first entry.
    let leaking = format!("{} /Users/SYNTHETIC-person/notes", entries[0]);
    fixture.write(&file, &text.replacen(&entries[0], &leaking, 1));
    fixture.commit("an entry holding a home path");
    let output = fixture.run(&["--redact", "doctor", "--fix"]);
    assert!(
        fixture.read(&file).contains("<redacted:home-path>"),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let (_, report) = doctor(&fixture, &[]);
    assert!(
        of_kind(&report, "timeline_rewritten").is_empty(),
        "{report:#}"
    );
    // A hand edit that blanks words with a redaction marker is still a rewrite.
    let text = fixture.read(&file);
    let edited = entries[1].replacen(" · ", " · <redacted:token> ", 1);
    assert_ne!(edited, entries[1]);
    fixture.write(&file, &text.replacen(&entries[1], &edited, 1));
    let (_, report) = doctor(&fixture, &[]);
    assert!(
        !of_kind(&report, "timeline_rewritten").is_empty(),
        "{report:#}"
    );
}

/// REQ-history-012 (#374, with #407's in-place redaction), TC-history-a-redacting-save-leaves-no-timeline-rewrite:
/// a save under `--redact`, such as `checkpoint --decision`, redacts a leak an older
/// Chough left in a committed Timeline entry where it stands, and the next `doctor`
/// reports no `timeline_rewritten`, since the entry equals HEAD's redacted again; the
/// save also says how many values it redacted.
#[test]
fn a_redacting_save_leaves_no_timeline_rewrite() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.ok(&["stage", "advance", "--json"]);
    let file = fixture.session_file();
    let text = fixture.read(&file);
    let entry = text
        .lines()
        .find(|line| line.starts_with("- 20") && line.contains(" · "))
        .unwrap_or_else(|| panic!("{text}"))
        .to_string();
    // An older Chough let a home path into the entry's text, before its `^t-` ID.
    let leaking = entry.replacen(" ^t-", " /Users/SYNTHETIC-person/notes ^t-", 1);
    assert_ne!(leaking, entry);
    fixture.write(&file, &text.replacen(&entry, &leaking, 1));
    fixture.commit("an entry holding a home path");
    let output = fixture.run(&[
        "--redact",
        "checkpoint",
        "--decision",
        "SYNTHETIC keep going",
    ]);
    let said = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(output.status.success(), "{said}");
    assert!(
        said.contains("redacted 1 value(s) in the session record"),
        "{said}"
    );
    let saved = fixture.read(&file);
    assert!(!saved.contains("/Users/SYNTHETIC-person"), "{saved}");
    assert!(saved.contains("<redacted:home-path>"), "{saved}");
    let (_, report) = doctor(&fixture, &[]);
    assert!(
        of_kind(&report, "timeline_rewritten").is_empty(),
        "{report:#}"
    );
}

/// REQ-records-014 (#402), TC-records-the-spec-walk-follows-no-link-and-is-bounded: with
/// `source_dirs = ["."]` and `specs/` holding a link to a spec outside the project, a
/// folder link outside it and two folder links back to the project, `doctor` and `init`
/// finish and give the advice they give without them; a `specs/` with more entries than
/// the walk reads gives the advice with a note naming the bound.
#[cfg(unix)]
#[test]
fn the_spec_walk_follows_no_link_and_is_bounded() {
    let outside = tempfile::tempdir().unwrap();
    std::fs::write(
        outside.path().join("outside.spec.md"),
        "---\nmodule: outside\nfiles:\n  - outside.py\n---\n# outside\n",
    )
    .unwrap();
    let fixture = Fixture::new();
    fixture.stubs();
    let config = "specs_dir = \"specs\"\nsource_dirs = [\".\"]\n";
    fixture.write(".specsync/config.toml", config);
    fixture.write(
        "specs/x/x.spec.md",
        "---\nmodule: x\nfiles:\n  - src/main.rs\n---\n# x\n",
    );
    let specs = fixture.root().join("specs");
    std::os::unix::fs::symlink(
        outside.path().join("outside.spec.md"),
        specs.join("outside.spec.md"),
    )
    .unwrap();
    std::os::unix::fs::symlink(outside.path(), specs.join("away")).unwrap();
    std::os::unix::fs::symlink(fixture.root(), specs.join("a")).unwrap();
    std::os::unix::fs::symlink(fixture.root(), specs.join("b")).unwrap();
    let started = std::time::Instant::now();
    let init = fixture.ok(&[
        "init",
        "--objective",
        "SYNTHETIC objective",
        "--intent-scope",
        "LIFE",
    ]);
    let advice = init["records_in_verification"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    assert!(advice.contains("for example [\"src\"]"), "{init:#}");
    assert!(!advice.contains("outside.py"), "{init:#}");
    let (_, report) = doctor(&fixture, &[]);
    assert!(
        started.elapsed() < std::time::Duration::from_secs(20),
        "init and doctor took {:?}",
        started.elapsed()
    );
    assert!(!report.to_string().contains("outside.py"), "{report:#}");

    for index in 0..4_100 {
        fixture.write(&format!("specs/many/{index}.md"), "x\n");
    }
    let init = fixture.ok(&["init"]);
    let advice = init["records_in_verification"].as_str().unwrap_or_default();
    assert!(
        advice.contains("The spec walk stopped at its bound of 4096 entries"),
        "{init:#}"
    );
}

/// A project holding `tests/fixtures/migrate/<name>`, committed.
fn migrate_fixture(name: &str) -> Fixture {
    fn copy(from: &Path, to: &Path) {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap().flatten() {
            let target = to.join(entry.file_name());
            if entry.path().is_dir() {
                copy(&entry.path(), &target);
            } else {
                fs::copy(entry.path(), target).unwrap();
            }
        }
    }
    let fixture = Fixture::new();
    copy(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/migrate")
            .join(name),
        fixture.root(),
    );
    fixture
}

/// #376 (REQ-cli-055, REQ-history-006), TC-cli-doctor-keeps-a-migrated-alias-pointer:
/// on a tree just migrated in place whose active pointer still holds a 0.5.x session
/// name, `chough doctor --fix` reports no `stale_pointer`, leaves the pointer
/// byte-identical, and `chough next` still shows that session.
#[test]
fn doctor_fix_keeps_a_pointer_that_names_an_open_session_by_alias() {
    let fixture = migrate_fixture("adopted");
    fixture.write(".chough/local/active-session", "open-one\n");
    fixture.commit("a 0.5.x project");
    let plan = fixture.ok(&["migrate", "--json"]);
    let digest = plan["plan_digest"].as_str().unwrap().to_string();
    let applied = fixture.ok(&[
        "migrate",
        "--apply",
        &digest,
        "--consent",
        "SYNTHETIC-human said migrate it (fixture)",
    ]);
    assert_eq!(applied["applied"], true, "{applied:#}");
    fixture.commit("migrated");
    let pointer = fs::read(fixture.root().join(".chough/local/active-session")).unwrap();
    let (_, report) = doctor(&fixture, &["--fix"]);
    assert!(
        !findings(&report)
            .iter()
            .any(|(kind, _, _)| kind == "stale_pointer"),
        "{report:#}"
    );
    assert_eq!(
        fs::read(fixture.root().join(".chough/local/active-session")).ok(),
        Some(pointer),
        "doctor --fix changed or removed the pointer"
    );
    let next = fixture.ok_text(&["next"]);
    assert!(next.contains("Open work one"), "{next}");
}

/// G2, #389 (REQ-history-012): after the move into done with the librarian on, the
/// `unfinished_archive` fix names the session's journal post with the folder's files and
/// the story; once the commit it names is made, `doctor --fix` finishes the archive and
/// the post is committed, not left untracked behind a clean report.
#[test]
fn the_unfinished_archive_fix_names_the_journal_post() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.ok(&["session", "new", "five", "--objective", "Five"]);
    fixture.commit("session");
    // Single moves into done: no `--to`, so no reason is needed without SpecSync.
    // intent, design, plan, build, test, accept, done: six moves.
    for _ in 0..6 {
        fixture.ok(&["stage", "advance", "--json"]);
    }
    let post = fs::read_dir(fixture.root().join("knowledge/journal"))
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .find(|name| name.ends_with("-five.md"))
        .expect("a journal post for the session");
    let (_, report) = doctor(&fixture, &[]);
    let finding = report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|finding| finding["kind"] == "unfinished_archive")
        .unwrap_or_else(|| panic!("{report:#}"))
        .clone();
    let fix = finding["fix"].as_str().unwrap_or_default().to_string();
    assert!(fix.contains(&post), "{fix}");
    let command = fix
        .split('`')
        .find(|part| part.starts_with("git add"))
        .unwrap_or_else(|| panic!("no commit command in {fix}"))
        .to_string();
    // The command as printed, with the test's identity and no signing.
    let ran = std::process::Command::new("sh")
        .args(["-c", &command])
        .envs([
            ("GIT_AUTHOR_NAME", "Test"),
            ("GIT_AUTHOR_EMAIL", "test@example.invalid"),
            ("GIT_COMMITTER_NAME", "Test"),
            ("GIT_COMMITTER_EMAIL", "test@example.invalid"),
            ("GIT_CONFIG_COUNT", "1"),
            ("GIT_CONFIG_KEY_0", "commit.gpgsign"),
            ("GIT_CONFIG_VALUE_0", "false"),
        ])
        .current_dir(fixture.root())
        .status()
        .unwrap();
    assert!(ran.success(), "{command}");
    doctor(&fixture, &["--fix"]);
    let status = std::process::Command::new("git")
        .args(["status", "--porcelain", "--", "knowledge/journal"])
        .current_dir(fixture.root())
        .output()
        .unwrap();
    assert!(
        String::from_utf8_lossy(&status.stdout).trim().is_empty(),
        "the post is still not committed: {}",
        String::from_utf8_lossy(&status.stdout)
    );
}

/// REQ-cli-093 (#584): the command the finding names, then `doctor --fix`, finish an
/// archive in a subdirectory.
#[test]
fn doctor_finishes_an_archive_in_a_subdirectory() {
    common::in_a_subdirectory(the_unfinished_archive_fix_names_the_journal_post);
}

/// Two sessions moved into done, each folder still holding its committed files.
fn two_unfinished_archives(fixture: &Fixture) -> (String, String) {
    fixture.init();
    for key in ["mine", "theirs"] {
        fixture.ok(&["session", "new", key, "--objective", key]);
        fixture.commit("session");
        // intent, design, plan, build, test, accept, done: six moves.
        for _ in 0..6 {
            fixture.ok(&["stage", "advance", "--json"]);
        }
        fixture.commit("archived");
    }
    (fixture.id_of("mine"), fixture.id_of("theirs"))
}

/// REQ-cli-080 (DRIVE-17): `--session` scopes doctor's session sweep. Naming an archived
/// story finishes that archive only and leaves another session's folder alone; without
/// `--session` every unfinished archive is still finished.
#[test]
fn doctor_fix_with_session_finishes_only_that_archive() {
    let fixture = Fixture::new();
    let (mine, theirs) = two_unfinished_archives(&fixture);
    let mine_dir = format!(".chough/sessions/{mine}");
    let theirs_dir = format!(".chough/sessions/{theirs}");
    assert!(fixture.exists(&mine_dir) && fixture.exists(&theirs_dir));

    let (_, report) = doctor(&fixture, &["--session", &mine]);
    let archives: Vec<&str> = report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|finding| finding["kind"] == "unfinished_archive")
        .map(|finding| finding["target"].as_str().unwrap())
        .collect();
    assert_eq!(archives, vec![mine.as_str()], "{report:#}");

    let (_, report) = doctor(&fixture, &["--fix", "--session", &mine]);
    assert!(!fixture.exists(&mine_dir), "{report:#}");
    assert!(fixture.exists(&theirs_dir), "{report:#}");

    fixture.commit("finish mine");
    let (_, report) = doctor(&fixture, &["--fix"]);
    assert!(!fixture.exists(&theirs_dir), "{report:#}");
}

/// REQ-cli-080: a `--session` name that is neither an open session nor an archived
/// story is refused, and nothing is written.
#[test]
fn doctor_refuses_a_session_name_it_cannot_resolve() {
    let fixture = Fixture::new();
    let (mine, _) = two_unfinished_archives(&fixture);
    let output = fixture.run(&["doctor", "--fix", "--session", "no-such-session"]);
    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("refused"), "{stderr}");
    assert!(fixture.exists(&format!(".chough/sessions/{mine}")));
}

/// REQ-history-016 (#408), TC-history-doctor-reads-uncommitted-records: an uncommitted
/// session whose stage is unknown, an uncommitted 0-byte evidence entry and an uncommitted
/// bug cut off inside its front matter each give an `unreadable` finding naming the file
/// and the reader's reason, the session's naming `chough session shelve <id>`; no output
/// holds an absolute path.
#[test]
fn doctor_reads_uncommitted_records() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.commit("fixture");
    let committed = fixture.active_id();
    fixture.ok(&["session", "new", "fresh-probe"]);
    let fresh = fixture.id_of("fresh-probe");
    let session = format!(".chough/sessions/{fresh}/session.md");
    let text = fixture.read(&session);
    let stage = text
        .lines()
        .find(|line| line.starts_with("stage:"))
        .unwrap()
        .to_string();
    fixture.write(&session, &text.replacen(&stage, "stage: nonsense", 1));
    let empty = format!(".chough/sessions/{committed}/evidence/2026-11-19-killed-run.md");
    fixture.write(&empty, "");
    let bug = ".chough/bugs/2026-11-19-cut-off-bug.md";
    fixture.write(
        bug,
        "---\nkind: bug\nid: 2026-11-19-cut-off-bug\ntitle: cut",
    );
    let output = fixture.run(&["doctor"]);
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(1), "{report:#}");
    let found = of_kind(&report, "unreadable");
    for target in [session.as_str(), empty.as_str(), bug] {
        let finding = found
            .iter()
            .find(|finding| finding["target"] == target)
            .unwrap_or_else(|| panic!("no unreadable finding for {target}: {report:#}"));
        assert!(
            finding["error"]
                .as_str()
                .is_some_and(|error| !error.is_empty()),
            "{finding:#}"
        );
    }
    let shelve = found
        .iter()
        .find(|finding| finding["target"] == session.as_str())
        .unwrap();
    assert!(
        shelve
            .to_string()
            .contains(&format!("chough session shelve {fresh}")),
        "{shelve:#}"
    );
    let root = fixture.root().to_string_lossy().into_owned();
    assert!(!said.contains(&root), "an absolute path: {said}");
}

/// REQ-history-016 (#408), TC-history-doctor-names-a-special-file-without-opening-it: a
/// FIFO, a socket and a folder at an evidence entry's name, none tracked, each give an
/// `unreadable` finding naming it relative to the project, and `chough doctor` finishes
/// within 10 seconds without opening the FIFO.
#[cfg(unix)]
#[test]
fn doctor_names_a_special_file_without_opening_it() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.commit("fixture");
    let id = fixture.active_id();
    let dir = fixture
        .root()
        .join(format!(".chough/sessions/{id}/evidence"));
    std::fs::create_dir_all(&dir).unwrap();
    let fifo = dir.join("2026-11-19-a-fifo.md");
    assert!(
        std::process::Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success()
    );
    // A socket's path must be short, so it is bound under /tmp and moved into place.
    let short = std::path::PathBuf::from(format!("/tmp/chs{}", std::process::id()));
    let _ = std::fs::remove_file(&short);
    let _socket = std::os::unix::net::UnixListener::bind(&short).unwrap();
    std::fs::rename(&short, dir.join("2026-11-19-a-socket.md")).unwrap();
    std::fs::create_dir_all(dir.join("2026-11-19-a-folder.md")).unwrap();
    let started = std::time::Instant::now();
    let (code, report) = doctor(&fixture, &[]);
    assert!(
        started.elapsed() < std::time::Duration::from_secs(10),
        "doctor took {:?}",
        started.elapsed()
    );
    assert_eq!(code, 1, "{report:#}");
    let found = of_kind(&report, "unreadable");
    for name in [
        "2026-11-19-a-fifo.md",
        "2026-11-19-a-socket.md",
        "2026-11-19-a-folder.md",
    ] {
        let target = format!(".chough/sessions/{id}/evidence/{name}");
        assert!(
            found
                .iter()
                .any(|finding| finding["target"] == target.as_str()),
            "no unreadable finding for {target}: {report:#}"
        );
    }
}

/// REQ-history-016 (#408), TC-history-doctor-skips-ignored-and-reports-once: a file under
/// `.chough/local/`, which Git ignores, gives no finding, an untracked macOS metadata file
/// is no record and gives none either, and a committed unreadable record is still
/// reported once.
#[test]
fn doctor_skips_ignored_files_and_reports_a_committed_record_once() {
    let fixture = Fixture::new();
    fixture.init();
    let id = fixture.active_id();
    let entry = format!(".chough/sessions/{id}/evidence/2026-11-19-broken.md");
    fixture.write(&entry, "");
    fixture.commit("a committed entry its reader refuses");
    fixture.write(".chough/local/2026-11-19-scratch.md", "not a record");
    fixture.write(
        &format!(".chough/sessions/{id}/evidence/._2026-11-19-broken.md"),
        "\u{0}\u{5}binary",
    );
    let (_, report) = doctor(&fixture, &[]);
    let found = of_kind(&report, "unreadable");
    assert_eq!(
        found
            .iter()
            .filter(|finding| finding["target"] == entry.as_str())
            .count(),
        1,
        "{report:#}"
    );
    assert!(
        found.iter().all(|finding| {
            let target = finding["target"].as_str().unwrap_or_default();
            !target.starts_with(".chough/local/") && !target.contains("/._")
        }),
        "{report:#}"
    );
}

/// REQ-cli-075 (FLOW-16): gate approvals an agent recorded as relayed claims are surfaced
/// by doctor as one advisory `relayed_approvals` finding that counts them and names each
/// one's session and gate, so a reviewer can audit the citations. The finding authenticates
/// nothing, records no decision, reads no native state, and never moves doctor's exit.
#[cfg(unix)]
#[test]
fn doctor_surfaces_a_relayed_gate_approval_as_an_advisory_finding() {
    let fixture = Fixture::new();
    fixture.configure_human();
    fixture.ok(&["init", "--objective", "Relay decisions", "--module", "cli"]);
    fixture.commit("a session");
    let (before, report) = doctor(&fixture, &[]);
    assert!(
        of_kind(&report, "relayed_approvals").is_empty(),
        "a tree with no relayed approval shows no finding: {report:#}"
    );

    // Two human decisions relayed at gates: the agent records each on the human's behalf.
    fixture.ok(&[
        "checkpoint",
        "--awaiting-human",
        "Intent approval",
        "--awaiting-human",
        "Design approval",
    ]);
    for gate in ["Intent approval", "Design approval"] {
        fixture.ok(&[
            "checkpoint",
            "--close-gate",
            gate,
            "--decided-by",
            "SYNTHETIC-human",
            "--words",
            "approved, proceed",
            "--where",
            "pi chat 01a2, 2026-12-13 about 20:21 UTC, relayed by pi",
            "--recorded-by",
            "pi-test",
        ]);
    }
    fixture.commit("two relayed approvals");

    no_native_reads(&fixture);
    let (after, report) = doctor(&fixture, &[]);
    let found = of_kind(&report, "relayed_approvals");
    assert_eq!(found.len(), 1, "{report:#}");
    assert_eq!(found[0]["advisory"], true, "{report:#}");
    assert_eq!(found[0]["count"], 2, "{report:#}");
    let mut gates: Vec<&str> = found[0]["approvals"]
        .as_array()
        .unwrap()
        .iter()
        .map(|approval| approval["gate"].as_str().unwrap())
        .collect();
    gates.sort();
    assert_eq!(
        gates,
        vec!["Design approval", "Intent approval"],
        "{report:#}"
    );
    let active = fixture.active_id();
    assert!(
        found[0]["approvals"]
            .as_array()
            .unwrap()
            .iter()
            .all(|approval| approval["session"].as_str() == Some(active.as_str())),
        "each approval names its session: {report:#}"
    );
    // Advisory: the finding records nothing, never moves doctor's exit, and its scan
    // reads no native state (REQ-cli-055).
    assert_eq!(
        after, before,
        "an advisory finding changed doctor's exit: {report:#}"
    );
    assert!(
        !fixture.exists(".native-calls"),
        "doctor made a native read"
    );
}

/// REQ-cli-075: on a long history the `relayed_approvals` list is bounded. `count` stays
/// the exact total; `approvals` names at most ten, the open session's first and then the
/// archived stories' newest first; `omitted` gives the number left out.
#[test]
fn doctor_bounds_the_relayed_approvals_list() {
    let fixture = Fixture::new();
    fixture.configure_human();
    fixture.ok(&["init", "--objective", "Relay decisions", "--module", "cli"]);
    fixture.ok(&["checkpoint", "--awaiting-human", "Open approval"]);
    fixture.ok(&[
        "checkpoint",
        "--close-gate",
        "Open approval",
        "--decided-by",
        "SYNTHETIC-human",
        "--words",
        "approved, proceed",
        "--where",
        "pi chat 01a2, 2026-12-13 about 20:21 UTC, relayed by pi",
        "--recorded-by",
        "pi-test",
    ]);
    // Eleven archived stories, one relayed approval each, dated 2026-11-01..11.
    for day in 1..=11 {
        let id = format!("2026-11-{day:02}-old-{day:02}");
        fixture.write(
            &format!(".chough/archive/sessions/{id}.md"),
            &format!(
                "---\nkind: session\nid: {id}\nstage: done\n---\n# Old {day}\n\n## Decisions and why\n\n- SYNTHETIC-human decided \"Archived approval {day:02}\": \"ok\" (pi chat, 2026-11-{day:02}); recorded by pi-test; a relayed claim, not authenticated\n"
            ),
        );
    }
    fixture.commit("twelve relayed approvals");

    no_native_reads(&fixture);
    let (_, report) = doctor(&fixture, &[]);
    let found = of_kind(&report, "relayed_approvals");
    assert_eq!(found.len(), 1, "{report:#}");
    assert_eq!(found[0]["count"], 12, "{report:#}");
    assert_eq!(found[0]["omitted"], 2, "{report:#}");
    let gates: Vec<&str> = found[0]["approvals"]
        .as_array()
        .unwrap()
        .iter()
        .map(|approval| approval["gate"].as_str().unwrap())
        .collect();
    let mut expected = vec!["Open approval".to_string()];
    expected.extend(
        (3..=11)
            .rev()
            .map(|day| format!("Archived approval {day:02}")),
    );
    assert_eq!(gates, expected, "{report:#}");
    assert!(
        !fixture.exists(".native-calls"),
        "doctor made a native read"
    );
}

/// REQ-cli-079: `chough doctor` reports an advisory `placeholder_objective` finding for an
/// open session that still holds the default placeholder objective, never moves doctor's
/// exit status, makes no native read, and reports nothing once a real objective is set.
#[test]
fn doctor_reports_advisory_placeholder_objective_and_exits_zero() {
    let fixture = Fixture::new();
    fixture.ok(&["init", "--objective", "Real objective", "--module", "cli"]);
    fixture.commit("clean session");
    let (before, clean) = doctor(&fixture, &[]);
    assert!(
        of_kind(&clean, "placeholder_objective").is_empty(),
        "{clean:#}"
    );

    fixture.ok(&["session", "new", "stub-obj"]);
    fixture.commit("placeholder session");
    let active = fixture.active_id();

    no_native_reads(&fixture);
    let (after, report) = doctor(&fixture, &[]);
    assert_eq!(
        after, before,
        "advisory finding must not change doctor's exit: {report:#}"
    );
    let found = of_kind(&report, "placeholder_objective");
    assert_eq!(found.len(), 1, "{report:#}");
    assert_eq!(found[0]["advisory"], true, "{report:#}");
    assert_eq!(found[0]["target"], active, "{report:#}");
    assert!(
        found[0]["fix"]
            .as_str()
            .unwrap_or_default()
            .contains("--objective"),
        "{report:#}"
    );
    assert!(
        !fixture.exists(".native-calls"),
        "doctor made a native read"
    );

    // Setting a real objective clears the finding.
    fixture.ok(&["checkpoint", "--objective", "Ship real objective"]);
    let (after_fix, after_report) = doctor(&fixture, &[]);
    assert_eq!(after_fix, before, "{after_report:#}");
    assert!(
        of_kind(&after_report, "placeholder_objective").is_empty(),
        "{after_report:#}"
    );
}

/// REQ-cli-079: `chough doctor` reports an advisory `ephemeral_tmp_path` finding for an
/// open session evidence file that references `/tmp/` or `/private/tmp/`, never moves
/// doctor's exit status, makes no native read, and reports nothing on a clean evidence file.
#[test]
fn doctor_reports_advisory_ephemeral_tmp_path_and_exits_zero() {
    let fixture = Fixture::new();
    fixture.ok(&[
        "init",
        "--objective",
        "Verify durable evidence",
        "--module",
        "cli",
    ]);
    fixture.commit("clean session");
    let (before, clean) = doctor(&fixture, &[]);
    assert!(
        of_kind(&clean, "ephemeral_tmp_path").is_empty(),
        "{clean:#}"
    );

    let active = fixture.active_id();
    let ev_path = format!(".chough/sessions/{active}/evidence/2026-12-16-temp-audit.md");
    fixture.write(
        &ev_path,
        "---\nkind: evidence\nid: 2026-12-16-temp-audit\noutcome: passed\n---\nReport saved to /tmp/audit-report.md\n",
    );

    no_native_reads(&fixture);
    let (after, report) = doctor(&fixture, &[]);
    assert_eq!(
        after, before,
        "advisory finding must not change doctor's exit: {report:#}"
    );
    let found = of_kind(&report, "ephemeral_tmp_path");
    assert_eq!(found.len(), 1, "{report:#}");
    assert_eq!(found[0]["advisory"], true, "{report:#}");
    assert_eq!(found[0]["target"], ev_path, "{report:#}");
    assert!(
        !fixture.exists(".native-calls"),
        "doctor made a native read"
    );

    // Replacing the ephemeral path with a durable path clears the finding.
    fixture.write(
        &ev_path,
        "---\nkind: evidence\nid: 2026-12-16-temp-audit\noutcome: passed\n---\nReport saved to knowledge/journal/audit-report.md\n",
    );
    let (clean_status, clean_report) = doctor(&fixture, &[]);
    assert_eq!(clean_status, before, "{clean_report:#}");
    assert!(
        of_kind(&clean_report, "ephemeral_tmp_path").is_empty(),
        "{clean_report:#}"
    );
}

/// REQ-cli-079: a project-relative path whose segments include a `tmp` folder is not an
/// ephemeral system temp path, so it gives no `ephemeral_tmp_path` finding; an absolute
/// path under the system temp root in the same file still does.
#[test]
fn doctor_ephemeral_tmp_path_ignores_project_relative_tmp_folders() {
    let fixture = Fixture::new();
    fixture.ok(&[
        "init",
        "--objective",
        "Relative tmp folders",
        "--module",
        "cli",
    ]);
    let active = fixture.active_id();
    let ev_path = format!(".chough/sessions/{active}/evidence/2026-12-17-relative-tmp.md");
    fixture.write(
        &ev_path,
        "---\nkind: evidence\nid: 2026-12-17-relative-tmp\noutcome: passed\n---\nFixtures under ./tmp/out, target/tmp/cache and `build/tmp/x`.\n",
    );
    let (_, report) = doctor(&fixture, &[]);
    assert!(
        of_kind(&report, "ephemeral_tmp_path").is_empty(),
        "{report:#}"
    );

    for absolute in [
        "Report at /tmp/r.md",
        "Report at (/private/tmp/r.md)",
        "out=/tmp/r.md",
    ] {
        fixture.write(
            &ev_path,
            &format!(
                "---\nkind: evidence\nid: 2026-12-17-relative-tmp\noutcome: passed\n---\n{absolute}\n"
            ),
        );
        let (_, report) = doctor(&fixture, &[]);
        assert_eq!(
            of_kind(&report, "ephemeral_tmp_path").len(),
            1,
            "{absolute}: {report:#}"
        );
    }
}

/// #385: a `.{name}.{pid}.tmp` a kill -9 left beside the generated knowledge files is
/// named by doctor with its exact pid; `--fix` removes the one whose pid is dead and
/// keeps a live writer's, skipped with the reason.
#[cfg(unix)]
#[test]
fn doctor_fixes_a_dead_writers_temp_and_keeps_a_live_one() {
    let fixture = Fixture::new();
    fixture.init();
    // A certainly dead pid: a child that exited and was reaped.
    let dead = {
        let mut child = std::process::Command::new("true").spawn().unwrap();
        child.wait().unwrap();
        child.id()
    };
    let live = std::process::id();
    let dead_temp = format!("knowledge/.index.md.{dead}.tmp");
    let live_temp = format!("knowledge/journal/.feed.xml.{live}.tmp");
    fixture.write(&dead_temp, "partial\n");
    fixture.write(&live_temp, "partial\n");
    let (code, report) = doctor(&fixture, &[]);
    assert_eq!(code, 1, "{report}");
    let temps: Vec<&Value> = report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|finding| finding["kind"] == "stale_temp")
        .collect();
    assert_eq!(temps.len(), 2, "{report}");
    let dead_finding = temps
        .iter()
        .find(|finding| finding["target"].as_str().is_some_and(|t| t == dead_temp))
        .unwrap_or_else(|| panic!("no finding for {dead_temp}: {report}"));
    assert_eq!(
        dead_finding["fix"],
        format!("remove the temp file the writer with dead pid {dead} left behind"),
        "{dead_finding}"
    );
    // --fix removes the dead writer's temp and skips the live writer's.
    let (code, fixed) = doctor(&fixture, &["--fix"]);
    assert_eq!(code, 1, "{fixed}");
    assert!(
        !fixture.exists(&dead_temp),
        "the dead writer's temp is still there"
    );
    assert!(
        fixture.exists(&live_temp),
        "the live writer's temp was removed"
    );
    let kept = fixed["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|finding| {
            finding["kind"] == "stale_temp"
                && finding["target"].as_str().is_some_and(|t| t == live_temp)
        })
        .unwrap_or_else(|| panic!("no finding for {live_temp}: {fixed}"));
    assert_eq!(kept["status"], "skipped", "{kept}");
    assert!(
        kept["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("still running")),
        "{kept}"
    );
    std::fs::remove_file(fixture.root().join(&live_temp)).unwrap();
}

/// Regression: doctor only inspects Chough's two generated knowledge temp basenames
/// (`.index.md.<digits>.tmp` and `.feed.xml.<digits>.tmp`) so user-named files like
/// `.notes.999999.tmp` are never flagged or deleted, and PIDs above `i32::MAX` (including
/// `u32::MAX`) are treated as alive so they never wrap negative in `kill(pid, 0)`.
#[cfg(unix)]
#[test]
fn doctor_ignores_user_named_tmp_and_treats_overflow_pid_as_alive() {
    let fixture = Fixture::new();
    fixture.init();
    let user_note = "knowledge/.notes.999999.tmp";
    let user_journal = "knowledge/journal/.draft.999999.tmp";
    let overflow_max = format!("knowledge/.index.md.{}.tmp", u32::MAX);
    let overflow_min = format!("knowledge/.index.md.{}.tmp", (i32::MAX as u32) + 1);
    fixture.write(user_note, "user notes\n");
    fixture.write(user_journal, "user draft\n");
    fixture.write(&overflow_max, "partial\n");
    fixture.write(&overflow_min, "partial\n");

    let (code, report) = doctor(&fixture, &[]);
    assert_eq!(code, 1, "{report}");
    let temps: Vec<&Value> = report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|finding| finding["kind"] == "stale_temp")
        .collect();
    assert_eq!(
        temps.len(),
        2,
        "only generated temps should be flagged: {report}"
    );
    assert!(
        temps.iter().all(|finding| {
            let target = finding["target"].as_str().unwrap_or_default();
            target == overflow_max || target == overflow_min
        }),
        "user-named temp file was flagged: {report}"
    );

    let (code, fixed) = doctor(&fixture, &["--fix"]);
    assert_eq!(code, 1, "{fixed}");
    assert!(
        fixture.exists(user_note),
        "user-named .notes temp was deleted"
    );
    assert!(
        fixture.exists(user_journal),
        "user-named .draft temp was deleted"
    );
    assert!(
        fixture.exists(&overflow_max),
        "u32::MAX temp was deleted instead of treated as alive"
    );
    assert!(
        fixture.exists(&overflow_min),
        "(i32::MAX + 1) temp was deleted instead of treated as alive"
    );
    for target in [&overflow_max, &overflow_min] {
        let kept = fixed["findings"]
            .as_array()
            .unwrap()
            .iter()
            .find(|finding| {
                finding["kind"] == "stale_temp"
                    && finding["target"].as_str() == Some(target.as_str())
            })
            .unwrap_or_else(|| panic!("no finding for {target}: {fixed}"));
        assert_eq!(kept["status"], "skipped", "{kept}");
        assert!(
            kept["reason"]
                .as_str()
                .is_some_and(|reason| reason.contains("still running")),
            "{kept}"
        );
    }
}

/// One evidence entry of the active session, as `chough evidence add` writes it.
fn evidence_entry(fixture: &Fixture, summary: &str) -> String {
    fixture.ok(&[
        "evidence",
        "add",
        "--criterion",
        "LIFE-1",
        "--requirement",
        "REQ-cli-001",
        "--contract",
        "specs/cli/cli.spec.md",
        "--kind",
        "human-observation",
        "--outcome",
        "passed",
        "--environment",
        "local",
        "--summary",
        summary,
    ])["observation"]
        .as_str()
        .unwrap()
        .to_string()
}

/// REQ-cli-089 (chough #539 C2.3), TC-cli-doctor-fix-lists-moves: `chough doctor --fix`
/// prints one line per path it deletes before acting on it, so the operator sees every
/// path before the change happens, not after.
#[cfg(unix)]
#[test]
fn doctor_fix_lists_every_path_it_moves_or_deletes_before_acting() {
    let fixture = Fixture::new();
    fixture.stubs();
    fixture.init();
    fixture.commit("start");
    let id = fixture.active_id();
    let entry = evidence_entry(&fixture, "SYNTHETIC check the finish removes");
    fixture.commit("a session with one entry");
    // The entry's bytes before the close ingests and removes it: a leftover a past
    // archive left in the session folder is written back from these after the close.
    let entry_bytes = std::fs::read(
        fixture
            .root()
            .join(format!(".chough/sessions/{id}/evidence/{entry}.md")),
    )
    .unwrap();
    fixture.ok(&[
        "session",
        "close",
        &id,
        "--reason",
        "SYNTHETIC done elsewhere",
    ]);
    fixture.commit("the session closed");
    // A leftover a past archive left in the session folder: the finish removes it only
    // after printing its path.
    let leftover = format!(".chough/sessions/{id}/evidence/{entry}.md");
    std::fs::create_dir_all(
        fixture
            .root()
            .join(format!(".chough/sessions/{id}/evidence")),
    )
    .unwrap();
    std::fs::write(fixture.root().join(&leftover), &entry_bytes).unwrap();
    fixture.commit("a leftover, as an earlier release left it");

    let output = fixture.run(&["doctor", "--fix"]);
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    let report: Value = serde_json::from_slice(&output.stdout).unwrap();
    let finding = report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|finding| finding["kind"] == "unfinished_archive")
        .unwrap_or_else(|| panic!("{report:#}"))
        .clone();
    assert_eq!(finding["status"], "fixed", "{report:#}");
    // One line per deleted path, printed before the acting: the leftover's path is
    // named, and the folder goes only after its paths were listed.
    assert!(
        stderr.contains(&leftover),
        "doctor --fix did not name {leftover}: {stderr}"
    );
    assert!(!fixture.exists(&leftover), "the leftover survived the fix");
    assert!(
        !fixture.exists(&format!(".chough/sessions/{id}")),
        "the folder survived the fix"
    );
}

/// REQ-cli-089 (chough #539 C2.3) and REQ-records-017,
/// TC-cli-next-pending-archive-review: `chough next` routes a pending archive move to
/// reviewing it — naming the marker and the moved paths and the review action — and
/// never instructs deletion while the move is pending.
#[test]
fn next_routes_a_pending_archive_move_to_review_before_any_deletion() {
    // Unrelated staged work: chough cannot make a commit holding exactly the move,
    // so the archive step writes a pending marker instead of sweeping the staged file
    // into its own commit.
    let fixture = Fixture::new();
    fixture.stubs();
    fixture.init();
    fixture.commit("start");
    let id = fixture.active_id();
    // A held evidence entry the close ingests and removes, plus a committed record beyond
    // it: the held entry is ingested, so the note is the file the move carries and the
    // pending marker must name.
    evidence_entry(&fixture, "SYNTHETIC check the move must review");
    let note = format!(".chough/sessions/{id}/notes.md");
    fixture.write(&note, "SYNTHETIC a note beyond session.md\n");
    fixture.commit("a session with a note beyond session.md");
    fixture.write("staged.txt", "SYNTHETIC staged work\n");
    fixture.git(&["add", "--", "staged.txt"]);
    fixture.ok(&[
        "session",
        "close",
        &id,
        "--reason",
        "SYNTHETIC work landed elsewhere",
    ]);
    let marker = format!(".chough/archive/pending-archive-{id}");
    assert!(
        fixture.exists(&marker),
        "the archive step wrote no pending marker"
    );

    let shown = fixture.ok_text(&["next"]);
    // The pending move is routed to review, naming the marker and the moved paths.
    assert!(shown.contains(&marker), "{shown}");
    assert!(
        shown.contains(&format!(".chough/archive/sessions/{id}/notes.md")),
        "{shown}"
    );
    assert!(shown.contains("Review the pending archive move"), "{shown}");
    // It never instructs deletion while the move is pending.
    assert!(!shown.contains("Finish the archive"), "{shown}");
    assert!(!shown.contains("git rm"), "{shown}");
    let view = fixture.ok(&["next", "--json"]);
    assert_eq!(view["pending_archive"]["session"], id.as_str(), "{view:#}");
    assert!(
        !view["pending_archive"]["moved"]
            .as_array()
            .unwrap_or_else(|| panic!("{view:#}"))
            .is_empty(),
        "{view:#}"
    );
}

/// REQ-cli-089 (chough #539 C2), TC-cli-leaks-names-unreferenced: `chough doctor --leaks`
/// flags every file a past archive left unreferenced under `.chough/sessions/` — a path
/// that belongs to no open session and is not carried by its session's archive — naming
/// the path and the session it belonged to.
#[cfg(unix)]
#[test]
fn leaks_names_files_left_unreferenced_under_sessions_by_a_past_archive() {
    let fixture = Fixture::new();
    fixture.stubs();
    fixture.init();
    fixture.commit("start");
    let id = fixture.active_id();
    let entry = evidence_entry(&fixture, "SYNTHETIC check the archive carries");
    fixture.commit("a session with one entry");
    fixture.ok(&[
        "session",
        "close",
        &id,
        "--reason",
        "SYNTHETIC done elsewhere",
    ]);
    fixture.commit("the session closed");
    // A file a past archive left behind: created under the session folder after the
    // archive carried everything away. A carried file is not a leak.
    let stray = format!(".chough/sessions/{id}/evidence/stray.md");
    fixture.write(&stray, "SYNTHETIC left behind by the archive\n");

    let (code, report) = doctor(&fixture, &["--leaks"]);
    assert_eq!(code, 1, "{report:#}");
    let leaked: Vec<&Value> = report["findings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|finding| finding["kind"] == "unreferenced_archive_file")
        .collect();
    assert_eq!(leaked.len(), 1, "{report:#}");
    assert_eq!(leaked[0]["target"], stray.as_str(), "{report:#}");
    assert!(
        leaked[0].to_string().contains(&id),
        "the finding does not name the session it belonged to: {report:#}"
    );
    // The carried entry is not named: the archive holds it.
    assert!(
        !report["findings"]
            .as_array()
            .unwrap()
            .iter()
            .any(|finding| {
                finding["kind"] == "unreferenced_archive_file"
                    && finding["target"].as_str().is_some_and(|target| {
                        target.contains(&format!(".chough/sessions/{id}/evidence/{entry}.md"))
                    })
            }),
        "{report:#}"
    );
}
