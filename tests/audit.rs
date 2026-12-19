//! Audit-finding attribution (REQ-cli-086, #531): when another change is open on
//! the base beside the session's, the audit step the verify lane runs, `chough
//! next` and `chough doctor` say whose finding each one is. A finding of another
//! change carries its id and a `not yours` marker with the wait-or-ask advice
//! instead of a raw specsync fix. These tests fail against main and pass after
//! the change; a single-change tree keeps its output and exit codes as before.

mod common;

use common::Fixture;

/// A specsync stub: `change audit` answers from fixture files (`.stub-audit-clean`
/// for a clean pass; `.stub-audit-findings` holds the finding texts, one per
/// line, without the `error: ` prefix), and every other call reports status like
/// the default stub, echoing the requested change id.
#[cfg(unix)]
const AUDIT_STUB: &str = r#"#!/bin/sh
if [ -f .stub-count ]; then echo "$*" >>.stub-calls; fi
if [ "$1" = --version ]; then printf 'specsync 6.4.1\n'; exit 0; fi
if [ "$1" = change ] && [ "$2" = audit ]; then
    printf 'Auditing active changes (2)...\n'
    if [ ! -f .stub-audit-clean ]; then
        if [ -f .stub-audit-findings ]; then
            while IFS= read -r finding || [ -n "$finding" ]; do
                printf 'error: %s\n' "$finding" >&2
            done < .stub-audit-findings
        fi
        exit 1
    fi
    printf 'audit passed (2 active)\n'
    exit 0
fi
state=$(cat .stub-state 2>/dev/null || echo draft)
printf '{"summary":{"id":"%s","state":"%s","next_action":"stub next action","approval_valid":true,"correction_valid":true},"change":{"id":"%s","state":"%s","affected_specs":[],"no_spec_change":true}}\n' "$3" "$state" "$3" "$state"
"#;

/// A session whose native change is `mine`, with `mine` (declaring src/mine.rs)
/// and `other` (declaring src/theirs.rs) open on the base, and the audit stub in
/// place. `findings` are the raw finding texts the stub reports.
#[cfg(unix)]
fn two_changes(findings: &[&str]) -> Fixture {
    let fixture = session("mine", &["src/mine.rs"], findings);
    fixture.write(
        ".specsync/changes/other/state.json",
        "{\"id\":\"other\",\"state\":\"draft\",\"affected_specs\":[\"cli\"],\"affected_paths\":[\"src/theirs.rs\"]}\n",
    );
    fixture
}

/// A session whose native change is `mine` and the only open change on the base.
#[cfg(unix)]
fn only_mine(findings: &[&str]) -> Fixture {
    session("mine", &["src/mine.rs"], findings)
}

#[cfg(unix)]
fn session(change: &str, paths: &[&str], findings: &[&str]) -> Fixture {
    let fixture = Fixture::new();
    fixture.stubs();
    fixture.write("bin/specsync", AUDIT_STUB);
    fixture.executable("bin/specsync");
    fixture.write(".stub-count", "");
    fixture.native("approved");
    fixture.init();
    fixture.write(
        ".specsync/sdd.json",
        "{\"enabled\": true, \"verification_ignored_paths\": [\".chough/sessions/\", \".chough/archive/\", \".chough/bugs/\"]}\n",
    );
    fixture.ok(&["checkpoint", "--native-change", change]);
    fixture.no_spec_approval(change);
    let paths: Vec<String> = paths.iter().map(|path| format!("\"{path}\"")).collect();
    fixture.write(
        &format!(".specsync/changes/{change}/state.json"),
        &format!(
            "{{\"id\":\"{change}\",\"state\":\"approved\",\"affected_specs\":[\"cli\"],\"affected_paths\":[{}]}}\n",
            paths.join(",")
        ),
    );
    if !findings.is_empty() {
        fixture.write(".stub-audit-findings", &findings.join("\n"));
    }
    fixture
}

/// #531: the audit step keeps SpecSync's output and exit code and says whose
/// finding each one is: another change's finding carries its id and a `not yours`
/// marker with the wait-or-ask advice, the session's own finding names the
/// chough wrapper, and a path-coverage finding splits per declaring change.
#[cfg(unix)]
#[test]
fn change_audit_labels_each_finding_with_its_owning_change() {
    let fixture = two_changes(&[
        "other: at least one acceptance criterion is required; run `specsync change answer other acceptance_criteria \"<observable outcome>\"`",
        "mine: at least one acceptance criterion is required; run `specsync change answer mine acceptance_criteria \"<observable outcome>\"`",
        "meaningful changed paths are not covered by an active change: src/theirs.rs, src/unclaimed.rs",
    ]);
    let output = fixture.run(&["change", "audit"]);
    assert_eq!(
        output.status.code(),
        Some(1),
        "SpecSync's exit code passes through unchanged"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("error: other: at least one acceptance criterion is required"),
        "SpecSync's own output stays unchanged: {stderr}"
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("[other] not yours"), "{stdout}");
    assert!(
        stdout.contains("wait for its owner or ask"),
        "the advice replaces editing: {stdout}"
    );
    assert!(stdout.contains("[mine] yours"), "{stdout}");
    assert!(
        stdout.contains("chough change answer mine acceptance_criteria"),
        "the session's own fix names the chough wrapper: {stdout}"
    );
    assert!(
        stdout.contains("src/theirs.rs: [other] not yours"),
        "the path is attributed to its declaring change: {stdout}"
    );
    assert!(
        stdout.contains("src/unclaimed.rs: unattributed"),
        "a path no change declares stays unattributed: {stdout}"
    );
}

/// #531: with no change other than the session's open, the audit step adds no
/// attribution lines and keeps SpecSync's output and exit code as before.
#[cfg(unix)]
#[test]
fn change_audit_adds_no_attribution_when_no_other_change_is_open() {
    let fixture = only_mine(&[
        "mine: at least one acceptance criterion is required; run `specsync change answer mine acceptance_criteria \"<observable outcome>\"`",
    ]);
    let output = fixture.run(&["change", "audit"]);
    assert_eq!(output.status.code(), Some(1));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        !stdout.contains("audit attribution"),
        "no attribution lines without another change: {stdout}"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("error: mine:"), "{stderr}");
}

/// #531: a clean audit adds no attribution lines, whatever else is open.
#[cfg(unix)]
#[test]
fn change_audit_adds_no_attribution_for_a_clean_audit() {
    let fixture = two_changes(&[]);
    fixture.write(".stub-audit-clean", "");
    let output = fixture.run(&["change", "audit"]);
    assert_eq!(output.status.code(), Some(0));
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("audit passed"), "{stdout}");
    assert!(!stdout.contains("audit attribution"), "{stdout}");
}

/// #531: `chough next` reports the same attribution when another change is open.
#[cfg(unix)]
#[test]
fn next_attributes_findings_of_other_open_changes() {
    let fixture = two_changes(&["other: at least one acceptance criterion is required"]);
    let view = fixture.ok(&["next", "--json"]);
    let attribution = &view["audit_attribution"];
    assert!(
        attribution.is_object(),
        "next reports the attribution: {view}"
    );
    assert_eq!(attribution["session_change"], "mine");
    assert_eq!(attribution["others"], serde_json::json!(["other"]));
    let lines = attribution["lines"]
        .as_array()
        .unwrap_or_else(|| panic!("no lines: {attribution}"));
    assert!(
        lines.iter().any(|line| {
            line.as_str()
                .is_some_and(|line| line.contains("[other] not yours"))
        }),
        "{lines:?}"
    );
    let text = fixture.ok_text(&["next"]);
    assert!(text.contains("[other] not yours"), "{text}");
}

/// #531 (DRIVE-2, DRIVE-15): `chough next` makes the extra audit read only when
/// another change is open; a single-change tree reads no audit and shows no
/// attribution, exactly as before.
#[cfg(unix)]
#[test]
fn next_reads_the_audit_only_when_another_change_is_open() {
    let fixture = two_changes(&["other: at least one acceptance criterion is required"]);
    fixture.ok(&["next", "--json"]);
    let calls = fixture.read(".stub-calls");
    assert!(
        calls.contains("change audit"),
        "next runs the audit when another change is open: {calls}"
    );

    let fixture = only_mine(&["mine: at least one acceptance criterion is required"]);
    let view = fixture.ok(&["next", "--json"]);
    assert!(view["audit_attribution"].is_null(), "{view}");
    let calls = fixture.read(".stub-calls");
    assert!(
        !calls.contains("change audit"),
        "no extra native read without another change: {calls}"
    );
}

/// #531: `chough doctor` reports the same attribution as an advisory finding
/// that never makes the run exit 1.
#[cfg(unix)]
#[test]
fn doctor_reports_other_change_findings_as_an_advisory_finding() {
    let fixture = two_changes(&["other: at least one acceptance criterion is required"]);
    let view = fixture.ok(&["doctor"]);
    let findings = view["findings"]
        .as_array()
        .unwrap_or_else(|| panic!("no findings: {view}"));
    let finding = findings
        .iter()
        .find(|finding| finding["kind"] == "audit_attribution")
        .unwrap_or_else(|| panic!("no audit_attribution finding: {view}"));
    assert_eq!(
        finding["advisory"], true,
        "the finding never makes doctor exit 1: {finding}"
    );
    let lines = finding["lines"]
        .as_array()
        .unwrap_or_else(|| panic!("no lines: {finding}"));
    assert!(
        lines.iter().any(|line| {
            line.as_str()
                .is_some_and(|line| line.contains("[other] not yours"))
        }),
        "{lines:?}"
    );
}

/// #531: with no other change open, doctor reports no audit finding at all.
#[cfg(unix)]
#[test]
fn doctor_reports_no_audit_finding_when_no_other_change_is_open() {
    let fixture = only_mine(&["mine: at least one acceptance criterion is required"]);
    let view = fixture.ok(&["doctor"]);
    let findings = view["findings"]
        .as_array()
        .unwrap_or_else(|| panic!("{view}"));
    assert!(
        findings
            .iter()
            .all(|finding| finding["kind"] != "audit_attribution"),
        "{view}"
    );
    let calls = fixture.read(".stub-calls");
    assert!(!calls.contains("change audit"), "{calls}");
}
