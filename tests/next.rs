//! The focused `chough next` view, its bounds and the one native read it shares with
//! `chough status` (REQ-cli-021, REQ-cli-003).

mod common;

use common::Fixture;
use serde_json::{Value, json};

/// The byte cap of each form of the next view.
const NEXT_LIMIT: usize = 16_384;

fn text(fixture: &Fixture, args: &[&str]) -> String {
    let output = fixture.run(args);
    assert!(
        output.status.success(),
        "{args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

/// `text` without its commands, each backticked span: the bound of a string the next
/// view shows counts only this text, since a command is never cut (F5).
fn outside_commands(text: &str) -> String {
    let mut outside = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('`') {
        let Some(close) = rest[open + 1..].find('`') else {
            break;
        };
        outside.push_str(&rest[..open]);
        rest = &rest[open + close + 2..];
    }
    outside.push_str(rest);
    outside
}

/// Every string anywhere in a JSON value.
fn strings(value: &Value, found: &mut Vec<String>) {
    match value {
        Value::String(text) => found.push(text.clone()),
        Value::Array(items) => items.iter().for_each(|item| strings(item, found)),
        Value::Object(map) => map.values().for_each(|item| strings(item, found)),
        _ => {}
    }
}

#[cfg(unix)]
fn approved_at_plan(id: &str) -> Fixture {
    let fixture = Fixture::new();
    fixture.stubs();
    fixture.write(".stub-count", "");
    fixture.native("approved");
    fixture.init();
    fixture.ok(&["checkpoint", "--native-change", id]);
    fixture.no_spec_approval(id);
    fixture.ok(&["stage", "advance", "--json"]);
    fixture.ok(&["stage", "skip", "--json", "--reason", "No visuals"]);
    fixture
}

#[cfg(unix)]
#[test]
fn next_prints_a_compact_action_view_as_text_by_default_and_json_with_a_flag() {
    let fixture = approved_at_plan("view-change");
    fixture.ok(&[
        "checkpoint",
        "--blocker",
        "The staging database is down",
        "--next-action",
        "Advance to build",
    ]);
    let next = fixture.ok(&["next", "--json"]);
    assert_eq!(next["schema_version"], 1);
    assert_eq!(next["view"], "next");
    assert_eq!(next["objective"], "Ship a focused change");
    assert_eq!(
        next["stage"],
        json!({"current": "plan", "status": "active", "iteration": 1, "callers": []})
    );
    let native = &next["native"];
    assert_eq!(native["change"], "view-change");
    assert_eq!(native["read"], "observed");
    assert_eq!(native["state"], "approved");
    assert_eq!(native["approval_valid"], true);
    assert_eq!(native["correction_valid"], true);
    assert_eq!(native["terminal_evidence"], Value::Null);
    assert_eq!(native["next_action"], "stub next action for approved");
    assert!(
        native["approved_deltas"]
            .as_str()
            .unwrap()
            .starts_with("no semantic deltas"),
        "{native}"
    );
    assert_eq!(next["gate"]["to"], "build");
    assert_eq!(next["gate"]["allowed"], true);
    assert_eq!(next["gate"]["label"], "native:approved");
    assert_eq!(
        next["next_valid_action"]["action"],
        "Continue plan: Advance to build"
    );
    assert!(next["next_valid_action"]["reason"].is_string());
    assert_eq!(next["awaiting_human"], json!({"total": 0, "items": []}));
    assert_eq!(
        next["blockers"],
        json!({"total": 1, "items": ["The staging database is down"]})
    );
    assert_eq!(next["blocking_bugs"], json!({"total": 0, "items": []}));
    assert_eq!(next["other_open_bugs"], 0);
    assert_eq!(next["full_view"], "chough status");
    assert_eq!(next["truncated"], false);
    for full_only in [
        "native_specsync",
        "native_summary",
        "snapshot",
        "observation_references",
        "checkpoint",
        "open_bugs",
    ] {
        assert!(next.get(full_only).is_none(), "{full_only} in {next}");
    }

    // Text is the default and carries the same decision.
    let shown = text(&fixture, &["next"]);
    assert!(serde_json::from_str::<Value>(&shown).is_err(), "{shown}");
    for line in [
        "Objective: Ship a focused change",
        "Stage: plan (active, iteration 1)",
        "Native change: view-change",
        "Next: Continue plan: Advance to build",
        "Blockers: 1",
        "The staging database is down",
        "Full view: chough status",
    ] {
        assert!(shown.contains(line), "missing {line:?} in:\n{shown}");
    }

    // Status stays the full JSON view with its fields, and says so in its help.
    let status = fixture.ok(&["status"]);
    for field in [
        "checkpoint",
        "native_specsync",
        "native_summary",
        "snapshot",
        "observations",
        "observation_references",
        "open_bugs",
        "blocking_bugs",
        "session_next_action",
    ] {
        assert!(status.get(field).is_some(), "{field} missing from status");
    }
    assert_eq!(
        status["next_valid_action"],
        next["next_valid_action"]["action"]
    );
    let help = text(&fixture, &["status", "--help"]);
    assert!(help.contains("always prints JSON"), "{help}");
}

#[cfg(unix)]
#[test]
fn next_and_status_each_read_native_status_once_and_agree_on_the_action() {
    let fixture = approved_at_plan("one-read");
    let mut seen = vec![];
    for stage in ["plan", "build", "test", "accept"] {
        if stage != "plan" {
            fixture.ok(&["stage", "advance", "--json"]);
        }
        fixture.native_calls();
        let next = fixture.ok(&["next", "--json"]);
        assert_eq!(fixture.native_calls(), 1, "next at {stage}");
        text(&fixture, &["next"]);
        assert_eq!(fixture.native_calls(), 1, "text next at {stage}");
        let status = fixture.ok(&["status", "--json"]);
        assert_eq!(fixture.native_calls(), 1, "status at {stage}");
        assert_eq!(next["stage"]["current"], stage);
        assert_eq!(
            status["next_valid_action"], next["next_valid_action"]["action"],
            "{stage}"
        );
        seen.push(next["gate"]["label"].clone());
    }
    // The gate for the next main stage is evaluated on that one response.
    assert_eq!(
        seen,
        vec![
            json!("native:approved"),
            json!("native:approved"),
            json!("native:approved"),
            json!("refused:native-approved"),
        ]
    );
    // Agreement holds for a refused gate and for a human gate too.
    fixture.write(".stub-approval", "false\n");
    fixture.ok(&["checkpoint", "--awaiting-human", "Implementation review"]);
    let next = fixture.ok(&["next", "--json"]);
    let status = fixture.ok(&["status", "--json"]);
    assert_eq!(
        status["next_valid_action"],
        next["next_valid_action"]["action"]
    );
    assert!(
        next["next_valid_action"]["action"]
            .as_str()
            .unwrap()
            .contains("Implementation review")
    );
}

#[cfg(unix)]
#[test]
fn both_forms_stay_within_the_cap_with_totals_for_large_records() {
    let fixture = Fixture::new();
    fixture.stubs();
    fixture.native("approved");
    fixture.init();
    fixture.ok(&["checkpoint", "--native-change", "large-records"]);
    fixture.no_spec_approval("large-records");
    // A native response near the 4 MiB parse bound with an 8 KiB next action.
    fixture.write(
        "bin/specsync",
        "#!/bin/sh\necho \"$*\" >>.stub-calls\nnext=$(head -c 8192 /dev/zero | tr '\\0' n)\npad=$(head -c 4100000 /dev/zero | tr '\\0' x)\nprintf '{\"summary\":{\"state\":\"approved\",\"next_action\":\"%s\",\"approval_valid\":true,\"correction_valid\":true},\"change\":{\"affected_specs\":[],\"no_spec_change\":true},\"acceptance_entries\":\"%s\"}\\n' \"$next\" \"$pad\"\n",
    );
    fixture.executable("bin/specsync");
    fixture.write(".gitignore", ".stub-*\n");
    fixture.commit("fixture");

    // 500 observations that are present but stale (historical), each referenced by four
    // bugs, 7 unreferenced ones and 1 current referenced one.
    let stale = |id: &str| {
        json!({
            "schema_version": 2,
            "id": id,
            "criteria": ["LIFE-1"],
            "requirements": ["REQ-cli-001"],
            "contracts": ["specs/cli/cli.spec.md"],
            "kind": "product-test",
            "outcome": "passed",
            "environment": "local",
            "summary": format!("fixture observation {id}"),
            "artifacts": [],
            "artifact_fingerprints": {},
            "observed_at_unix_seconds": 1_700_000_000,
            "snapshot": {"revision": "0".repeat(40), "dirty": false, "fingerprint": "0".repeat(64)},
            "provenance": "fixture",
        })
    };
    let ids: Vec<String> = (0..500)
        .map(|index| format!("2026-11-10-stale-{index:03}"))
        .collect();
    let loose: Vec<String> = (0..7)
        .map(|index| format!("2026-11-10-loose-{index}"))
        .collect();
    for id in ids.iter().chain(&loose) {
        write_entry(&fixture, &stale(id));
    }
    for (index, scope) in ["blocking", "blocking", "in-scope", "out-of-scope"]
        .iter()
        .enumerate()
    {
        let id = format!("BUG-{:04}", index + 1);
        let linked: Vec<&str> = ids.iter().map(String::as_str).collect();
        fixture.bug_md(&id, scope, "open", &linked);
    }
    let added = fixture.run(&[
        "evidence",
        "add",
        "--criterion",
        "LIFE-1",
        "--requirement",
        "REQ-cli-001",
        "--contract",
        "specs/cli/cli.spec.md",
        "--kind",
        "structural",
        "--outcome",
        "passed",
        "--environment",
        "local",
        "--summary",
        "Current observation",
    ]);
    assert!(
        added.status.success(),
        "{}",
        String::from_utf8_lossy(&added.stderr)
    );

    let added: Value = serde_json::from_slice(&added.stdout).unwrap();
    let current_id = added["observation"].as_str().unwrap();
    assert!(
        fixture.exists(added["recorded"].as_str().unwrap()),
        "{added}"
    );

    // 40 human gates and 40 blockers. The session record is bounded at 64 KiB, so six
    // of each are 4 KiB long, the most that fits beside the rest, and they come first.
    let mut session = fixture.session();
    let long = |prefix: &str, index: usize| {
        let mut text = format!("{prefix} {index:02} ");
        text.push_str(&"w".repeat(4_096 - text.len()));
        text
    };
    let list = |prefix: &str| -> Vec<String> {
        (0..40)
            .map(|index| {
                if index < 6 {
                    long(prefix, index)
                } else {
                    format!("{prefix} {index:02}")
                }
            })
            .collect()
    };
    session["awaiting_human"] = json!(list("Gate"));
    session["blockers"] = json!(list("Blocker"));
    session["observations"] = json!([current_id, "2026-11-10-stale-000"]);
    session["bugs"] = json!(["BUG-0001", "BUG-0002"]);
    session["next_action"] = json!("n".repeat(4_096));
    session["objective"] = json!("o".repeat(4_000));
    let session_text = write_session(&fixture, &session);
    assert!(
        session_text.len() <= common::CHECKPOINT_CAP,
        "{}",
        session_text.len()
    );

    fixture.native_calls();
    let raw = text(&fixture, &["next", "--json"]);
    assert_eq!(fixture.native_calls(), 1);
    assert!(raw.len() <= NEXT_LIMIT, "JSON form is {} bytes", raw.len());
    let next: Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(next["awaiting_human"]["total"], 40);
    assert_eq!(next["blockers"]["total"], 40);
    assert_eq!(next["blocking_bugs"]["total"], 2);
    assert_eq!(next["other_open_bugs"], 2);
    let observations = &next["observations"];
    assert_eq!(observations["needs_attention_total"], 500);
    assert_eq!(observations["referenced_current"], 1);
    assert_eq!(observations["unreferenced"], 7);
    for list in [
        &next["awaiting_human"]["items"],
        &next["blockers"]["items"],
        &next["blocking_bugs"]["items"],
        &observations["items"],
    ] {
        assert!(list.as_array().unwrap().len() <= 10, "{list}");
    }
    for item in observations["items"].as_array().unwrap() {
        assert_eq!(item["label"], "historical", "{item}");
        assert!(item["referenced_by"].as_array().unwrap().len() <= 3);
    }
    let mut found = vec![];
    strings(&next, &mut found);
    for value in &found {
        let outside = outside_commands(value);
        assert!(outside.len() <= 512, "{} bytes: {value:.80}", outside.len());
    }
    assert!(next["objective"].as_str().unwrap().ends_with(" [cut]"));
    assert!(
        next["native"]["next_action"]
            .as_str()
            .unwrap()
            .ends_with(" [cut]")
    );
    assert!(
        next["awaiting_human"]["items"][0]
            .as_str()
            .unwrap()
            .ends_with(" [cut]")
    );
    let shown_items = next["awaiting_human"]["items"].as_array().unwrap().len()
        + next["blockers"]["items"].as_array().unwrap().len()
        + observations["items"].as_array().unwrap().len();
    assert_eq!(next["truncated"], shown_items < 30, "{next}");

    let shown = text(&fixture, &["next"]);
    assert_eq!(fixture.native_calls(), 1);
    assert!(
        shown.len() <= NEXT_LIMIT,
        "text form is {} bytes",
        shown.len()
    );
    for total in [
        "Human gates: 40",
        "Blockers: 40",
        "Blocking bugs: 2 (BUG-0001, BUG-0002; 2 other open",
        "Observations needing attention: 500",
        "1 referenced current, 7 unreferenced",
        "Full view: chough status",
    ] {
        assert!(shown.contains(total), "missing {total:?} in:\n{shown}");
    }
    assert!(!shown.contains(&"x".repeat(100)), "raw native output shown");
    assert!(!shown.contains(&"w".repeat(600)), "an uncut string shown");

    // Status keeps everything, as the full view.
    let status = fixture.ok(&["status", "--json"]);
    assert_eq!(fixture.native_calls(), 1);
    assert_eq!(
        status["checkpoint"]["awaiting_human"]
            .as_array()
            .unwrap()
            .len(),
        40
    );
    assert_eq!(status["observations"].as_array().unwrap().len(), 508);
    // The view cuts the shared action around its commands, which follow the cut whole
    // (F5); status shows it whole.
    let action = next["next_valid_action"]["action"].as_str().unwrap();
    let (kept, commands) = action.split_once(" [cut]").expect(action);
    let whole = status["next_valid_action"].as_str().unwrap();
    assert!(whole.starts_with(kept), "{action}");
    assert!(
        commands.trim_start().starts_with('`') && commands.ends_with('`'),
        "{action}"
    );
    for command in commands.split("` `") {
        assert!(
            whole.contains(command.trim_matches([' ', '`'])),
            "{command}"
        );
    }

    // Strings that JSON escapes to six bytes per character stay within the cap too:
    // each string is bounded by its escaped length, not its raw length.
    let control = "\u{1}".repeat(600);
    let escaped = "\\u0001".repeat(600);
    fixture.write(
        "bin/specsync",
        &format!(
            "#!/bin/sh\necho \"$*\" >>.stub-calls\nprintf '%s\\n' '{{\"summary\":{{\"state\":\"{escaped}\",\"next_action\":\"{escaped}\",\"approval_valid\":true,\"correction_valid\":true,\"terminal_evidence\":{{\"validity\":\"{escaped}\"}}}},\"change\":{{\"affected_specs\":[],\"no_spec_change\":true}}}}'\n"
        ),
    );
    session["objective"] = json!(control);
    session["next_action"] = json!(control);
    // Within the 64 KiB session bound: four escaped strings in each list.
    let list = |prefix: &str| -> Vec<String> {
        (0..40)
            .map(|index| {
                if index < 4 {
                    control.clone()
                } else {
                    format!("{prefix} {index:02}")
                }
            })
            .collect()
    };
    session["awaiting_human"] = json!(list("Gate"));
    session["blockers"] = json!(list("Blocker"));
    let session_text = write_session(&fixture, &session);
    assert!(
        session_text.len() <= common::CHECKPOINT_CAP,
        "{}",
        session_text.len()
    );
    let raw = text(&fixture, &["next", "--json"]);
    assert!(raw.len() <= NEXT_LIMIT, "JSON form is {} bytes", raw.len());
    let next: Value = serde_json::from_str(&raw).unwrap();
    assert!(
        next["native"]["state"]
            .as_str()
            .unwrap()
            .ends_with(" [cut]")
    );
    let mut found = vec![];
    strings(&next, &mut found);
    for value in &found {
        let width = serde_json::to_string(&outside_commands(value))
            .unwrap()
            .len()
            - 2;
        assert!(width <= 512, "{width} escaped bytes: {value:?}");
    }
    assert!(next["objective"].as_str().unwrap().ends_with(" [cut]"));
    assert_eq!(next["awaiting_human"]["total"], 40);
    let shown = text(&fixture, &["next"]);
    assert!(
        shown.len() <= NEXT_LIMIT,
        "text form is {} bytes",
        shown.len()
    );
}

// ---------------------------------------------------------------------------
// Fresh-agent handoff: archived-not-done guidance, recent decisions, the last failure
// and the lesson pointer (REQ-cli-021, REQ-cli-002).

/// done_action's new-cycle steps, shared by the archived-not-done action.
const NEW_CYCLE: &str = "Start a new cycle: chough stage reset --to intent --reason \"<why>\" (or --to plan when the approved intent already covers the new work), then chough change new \"<outcome>\" --spec <module> --path <path>, then chough checkpoint --native-change <id> --next-action \"<next step>\".";
const RESET: &str = "chough stage reset --to intent --reason \"<why>\"";
/// #460: a session left behind at an earlier stage is finished, not reset.
const FINISH_FIRST: &str = "Finish this session first: chough session finish archives it, recording the stages it never walked. Then: ";
/// After done the session is archived, so the next piece of work starts a new session
/// (REQ-cli-021, corrected in the 0.6.0 plan's Delta corrections).
const NEXT_WORK: &str = "Start the next piece of work in a new session: chough session new <key> --objective \"<outcome>\", then chough change new \"<outcome>\" --spec <module> --path <path>, then chough checkpoint --native-change <id> --next-action \"<next step>\".";
const NEXT_SESSION: &str = "chough session new <key> --objective \"<outcome>\"";

/// Split a suggested command into arguments, honoring double quotes.
fn words(command: &str) -> Vec<String> {
    let mut words = vec![];
    let mut word = String::new();
    let mut quoted = false;
    for character in command.chars() {
        match character {
            '"' => quoted = !quoted,
            ' ' if !quoted => {
                if !word.is_empty() {
                    words.push(std::mem::take(&mut word));
                }
            }
            _ => word.push(character),
        }
    }
    if !word.is_empty() {
        words.push(word);
    }
    words
}

/// Run a suggested `chough ...` command with its placeholders filled.
fn run_suggested(fixture: &Fixture, command: &str) -> Value {
    let command = command
        .replace("<why>", "New work after the archive")
        .replace("<key>", "next-work")
        .replace("<outcome>", "The next piece of work");
    let arguments = words(&command);
    assert_eq!(arguments[0], "chough", "{command}");
    let mut arguments: Vec<&str> = arguments[1..].iter().map(String::as_str).collect();
    // A suggested stage move prints its full report under --json (REQ-cli-008).
    if arguments.first() == Some(&"stage") {
        arguments.push("--json");
    }
    fixture.ok(&arguments)
}

/// A checkpoint at `stage` whose recorded native change is archived with authenticated
/// terminal evidence.
#[cfg(unix)]
fn archived_at(stage: &str) -> Fixture {
    archived_change_at(stage, "old-change")
}

/// The same with a named change, reached by advancing (not by a reset, which starts the
/// new cycle) while the change was approved, then archived.
#[cfg(unix)]
fn archived_change_at(stage: &str, change: &str) -> Fixture {
    let fixture = Fixture::new();
    fixture.stubs();
    fixture.native("approved");
    fixture.write(".stub-next", "merge the PR on GitHub if it is still open\n");
    fixture.init();
    fixture.ok(&["checkpoint", "--native-change", change]);
    fixture.no_spec_approval(change);
    while fixture.session()["stage"]["current"] != stage {
        fixture.ok(&[
            "stage",
            "advance",
            "--json",
            "--note",
            "Reached with the change approved",
        ]);
    }
    fixture.write(".stub-state", "archived\n");
    fixture.ok(&[
        "checkpoint",
        "--next-action",
        "specsync change check old-change --commit, then push",
    ]);
    fixture
}

fn observation(id: &str, outcome: &str, observed: u64) -> Value {
    json!({
        "schema_version": 2,
        "id": id,
        "criteria": ["LIFE-1"],
        "requirements": ["REQ-cli-001"],
        "contracts": ["specs/cli/cli.spec.md"],
        "kind": "product-test",
        "outcome": outcome,
        "environment": "local",
        "summary": format!("fixture observation {id}"),
        "artifacts": [],
        "artifact_fingerprints": {},
        "observed_at_unix_seconds": observed,
        "snapshot": {"revision": "0".repeat(40), "dirty": false, "fingerprint": "0".repeat(64)},
        "provenance": "fixture",
    })
}

/// The active session's evidence folder (REQ-cli-017).
fn evidence_dir(fixture: &Fixture) -> std::path::PathBuf {
    fixture
        .root()
        .join(format!(".chough/sessions/{}/evidence", fixture.active_id()))
}

/// A Unix time as the `YYYY-MM-DDTHH:MM:SSZ` an entry's `observed` holds.
fn iso(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64 + 719_468;
    let era = days.div_euclid(146_097);
    let day_of_era = days.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted + 2) / 5 + 1;
    let month = if shifted < 10 {
        shifted + 3
    } else {
        shifted - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    let time = seconds % 86_400;
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        time / 3_600,
        time % 3_600 / 60,
        time % 60
    )
}

/// Write an observation as an evidence entry of the active session, in the front matter
/// `evidence add` writes (REQ-cli-017), by hand so that its recorded time, revision and
/// inputs are the fixture's. The values are plain scalars, so none is quoted.
fn write_entry(fixture: &Fixture, value: &Value) {
    let id = value["id"].as_str().unwrap();
    let field = |key: &str| value[key].as_str().unwrap().to_string();
    let list = |key: &str, items: Vec<String>| {
        if items.is_empty() {
            format!("{key}: []\n")
        } else {
            let items: String = items.iter().map(|item| format!("  - {item}\n")).collect();
            format!("{key}:\n{items}")
        }
    };
    let strings = |key: &str| -> Vec<String> {
        value[key].as_array().map_or_else(Vec::new, |items| {
            items
                .iter()
                .map(|item| item.as_str().unwrap().to_string())
                .collect()
        })
    };
    let summary = field("summary");
    let mut front = format!(
        "kind: evidence\nid: {id}\naliases: []\nclaim: {summary}\nresult: {}\nevidence_kind: {}\n",
        field("outcome"),
        field("kind"),
    );
    if let Some(cases) = value["cases"].as_array().filter(|cases| !cases.is_empty()) {
        let of = |key: &str| {
            cases
                .iter()
                .map(|case| case[key].as_str().unwrap().to_string())
                .collect()
        };
        front.push_str(&list("case", of("id")));
        front.push_str(&list("case_digest", of("digest")));
    }
    let snapshot = &value["snapshot"];
    front.push_str(&format!(
        "revision: {}\n",
        snapshot["revision"].as_str().unwrap()
    ));
    if let Some(content) = snapshot["content"].as_str() {
        front.push_str(&format!("content: {content}\n"));
    }
    front.push_str(&format!("environment: {}\n", field("environment")));
    let artifacts = strings("artifacts");
    if !artifacts.is_empty() {
        front.push_str(&list("artifacts", artifacts.clone()));
        front.push_str("artifact_fingerprints:\n");
        for artifact in &artifacts {
            front.push_str(&format!(
                "  - path: {artifact}\n    digest: {}\n",
                value["artifact_fingerprints"][artifact].as_str().unwrap()
            ));
        }
    }
    for key in ["criteria", "requirements", "contracts"] {
        front.push_str(&list(key, strings(key)));
    }
    front.push_str(&format!(
        "limitations: []\nobserved: {}\n",
        iso(value["observed_at_unix_seconds"].as_u64().unwrap())
    ));
    fixture.write(
        &format!(".chough/sessions/{}/evidence/{id}.md", fixture.active_id()),
        &format!("---\n{front}---\n**{summary}.**\n"),
    );
}

/// Set a file's modification time to `seconds` after the Unix epoch.
fn set_mtime(path: &std::path::Path, seconds: u64) {
    let file = std::fs::File::options().write(true).open(path).unwrap();
    file.set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(seconds))
        .unwrap();
}

/// After the suggested reset the archived rule does not suggest another reset, although
/// the checkpoint still names the archived change until a new one is recorded: the
/// reset's new-cycle next action shows at intent, and at plan too, with the command
/// `chough change new` rather than the archived gate refusal (issue 76 item 5;
/// CLI-4 names the chough wrapper, never the raw command).
#[cfg(unix)]
fn assert_after_reset(fixture: &Fixture, from: &str) {
    let next = fixture.ok(&["next", "--json"]);
    let action = next["next_valid_action"]["action"].as_str().unwrap();
    let current = fixture.session()["stage"]["current"].clone();
    let current = current.as_str().unwrap();
    assert!(
        action.starts_with(&format!(
            "Continue {current}: New cycle from {from} after reset: "
        )),
        "{action}"
    );
    if current != "intent" {
        assert_eq!(
            next["next_valid_action"]["command"],
            "chough change new \"<outcome>\" --spec <module> --path <path>",
            "{next}"
        );
        assert!(!action.contains("refused:native-archived"), "{action}");
        // The gate itself stays refused: only the guidance changes after the reset.
        assert_eq!(next["gate"]["label"], "refused:native-archived", "{next}");
        assert_eq!(next["gate"]["allowed"], false, "{next}");
    }
    assert!(!action.contains("is archived while"), "{action}");
    assert_ne!(next["next_valid_action"]["command"], RESET, "{next}");
    let status = fixture.ok(&["status", "--json"]);
    assert_eq!(status["next_valid_action"], action);
}

/// Unfolded inbox entries are not Open threads until `chough inbox fold`. `chough next`
/// still names them, with the sender, so a second agent's report is not invisible.
#[test]
fn next_names_unfolded_inbox_entries_before_they_are_folded() {
    let fixture = Fixture::new();
    fixture.ok(&["session", "new", "alpha", "--objective", "Hear the inbox"]);
    let before = text(&fixture, &["next"]);
    assert!(!before.contains("Inbox:"), "{before}");
    let id = fixture.id_of("alpha");
    for (kind, body) in [
        ("question", "SYNTHETIC question"),
        ("completed", "SYNTHETIC done"),
    ] {
        fixture.ok(&[
            "inbox",
            "add",
            "--session",
            &id,
            "--from",
            "agent-2",
            "--kind",
            kind,
            "--text",
            body,
        ]);
    }
    let shown = text(&fixture, &["next"]);
    assert!(
        shown.contains("Inbox: 2 unfolded from agent-2 (chough inbox fold)"),
        "{shown}"
    );
    assert!(shown.contains("Open questions: none"), "{shown}");
    let next = fixture.ok(&["next", "--json"]);
    assert_eq!(next["inbox"]["unfolded"], 2, "{next}");
    assert_eq!(next["inbox"]["from"][0], "agent-2", "{next}");
    assert_eq!(next["inbox"]["from_total"], 1, "{next}");
}

#[cfg(unix)]
#[test]
fn an_archived_change_before_done_names_a_new_cycle_not_continue() {
    for stage in ["plan", "test", "accept"] {
        let fixture = archived_at(stage);
        fixture.write(".stub-count", "");
        let next = fixture.ok(&["next", "--json"]);
        assert_eq!(fixture.native_calls(), 1, "next at {stage}");
        let status = fixture.ok(&["status", "--json"]);
        assert_eq!(fixture.native_calls(), 1, "status at {stage}");
        let action = &next["next_valid_action"];
        let full = status["next_valid_action"].as_str().unwrap();
        let opening = format!(
            "The recorded native change is archived while the checkpoint is at {stage}, so this cycle's work is closed. "
        );
        let expected = if stage == "accept" {
            format!(
                "{opening}Record done first: chough stage advance (accept to done is allowed), which archives this session. Then: {NEXT_WORK}"
            )
        } else {
            format!("{opening}{FINISH_FIRST}{NEW_CYCLE}")
        };
        assert_eq!(full, expected, "status at {stage}");
        assert_eq!(action["action"], expected, "next at {stage}");
        assert!(!full.contains("Continue"), "{full}");
        assert!(!full.contains("Gate not open"), "{full}");
        assert!(!full.contains("specsync change check old-change"), "{full}");
        let reason = action["reason"].as_str().unwrap();
        assert!(
            reason.contains(&format!(
                "Native change old-change is archived while the checkpoint is at {stage}, with terminal evidence authenticated-history; continuing {stage} would work on a closed change."
            )),
            "{reason}"
        );
        assert!(
            reason.contains(
                "Native next action, check it first: merge the PR on GitHub if it is still open."
            ),
            "{reason}"
        );
        let command = action["command"].as_str().unwrap();
        assert_eq!(
            command,
            if stage == "accept" {
                "chough stage advance"
            } else {
                "chough session finish"
            },
            "{stage}"
        );
        // Text carries the same decision.
        let shown = text(&fixture, &["next"]);
        assert!(shown.contains(&format!("Next: {expected}")), "{shown}");
        assert!(shown.contains(&format!("  Run: {command}")), "{shown}");
        assert!(!shown.contains("Next: Continue"), "{shown}");

        // The suggested command, placeholders filled, succeeds.
        if stage == "accept" {
            // In 0.6.0 a session archives itself at done (REQ-history-006); a release
            // consent keeps it open so the done-stage assertions still apply.
            fixture.ok(&[
                "consent",
                "grant",
                "release",
                "--source",
                "Human: release it",
            ]);
            let advanced = run_suggested(&fixture, command);
            assert_eq!(advanced["applied"]["to"], "done", "{advanced}");
            // Kept open for the authorized release, next names it (REQ-cli-021).
            let done = fixture.ok(&["next", "--json"]);
            assert_eq!(
                done["next_valid_action"]["command"],
                "chough stage enter release --reason \"<request>\"",
                "{done:#}"
            );
            fixture.ok(&[
                "stage",
                "enter",
                "--json",
                "release",
                "--reason",
                "Requested",
            ]);
            let released = fixture.ok(&["stage", "advance", "--json"]);
            assert_eq!(
                released["applied"]["session_archive"]["status"], "archived",
                "{released:#}"
            );
            // Archived, the next piece of work starts in a new session.
            let next = fixture.ok(&["next", "--json"]);
            assert_eq!(
                next["next_valid_action"]["command"], NEXT_SESSION,
                "{next:#}"
            );
            let created = run_suggested(&fixture, NEXT_SESSION);
            assert_eq!(
                fixture.session()["objective"],
                "The next piece of work",
                "{created}"
            );
            assert_eq!(fixture.session()["stage"]["current"], "intent");
        } else {
            // #460: the suggested command finishes the stranded session instead of
            // resetting it: the story records the stages never walked and archives.
            // The stub's archived status stands in for the real archive; the
            // finalization record a real SpecSync leaves is what `finished` reads.
            let id = fixture.active_id();
            fixture.write(
                ".specsync/archive/changes/2026-12-16-old-change/finalization.json",
                "{\"schema_version\": 2, \"change_id\": \"old-change\", \"timestamp\": 700}\n",
            );
            fixture.commit("the archived cycle");
            let finished = run_suggested(&fixture, command);
            assert_eq!(finished["finished"], id, "{finished}");
            let story = fixture.read(&format!(".chough/archive/sessions/{id}.md"));
            assert!(
                story.contains("Finished without walking"),
                "{stage}: {story}"
            );
            assert!(
                story.contains("old-change was archived with its terminal evidence"),
                "{stage}: {story}"
            );
        }
        // The `--to plan` route starts the new cycle the same way.
        let fixture = archived_at(stage);
        let reset = run_suggested(&fixture, &RESET.replace("--to intent", "--to plan"));
        assert_eq!(reset["applied"]["to"], "plan", "{reset}");
        assert_after_reset(&fixture, stage);
    }

    // A real change ID of 150 characters: the action is not cut, so `next` keeps every
    // new-cycle step and agrees with `status`; the reason names the change.
    let long = format!("fresh-agent-handoff-{}", "x".repeat(130));
    assert_eq!(long.len(), 150);
    for stage in ["plan", "accept"] {
        let fixture = archived_change_at(stage, &long);
        let next = fixture.ok(&["next", "--json"]);
        let action = next["next_valid_action"]["action"].as_str().unwrap();
        assert!(!action.contains(" [cut]"), "{stage}: {action}");
        assert!(
            action.ends_with("--next-action \"<next step>\"."),
            "{stage}: {action}"
        );
        let status = fixture.ok(&["status", "--json"]);
        assert_eq!(status["next_valid_action"], action, "{stage}");
        let reason = next["next_valid_action"]["reason"].as_str().unwrap();
        assert!(
            reason.starts_with(&format!(
                "Native change {long} is archived while the checkpoint is at {stage}"
            )),
            "{reason}"
        );
        let shown = text(&fixture, &["next"]);
        assert!(shown.contains(&format!("Next: {action}")), "{shown}");
    }

    keeps_todays_action_when_something_else_applies();
}

/// Paused stages, awaiting-human gates, blocking bugs at test, an archive whose terminal
/// evidence does not authenticate and side stages keep today's action (part of
/// TC-cli-0126).
#[cfg(unix)]
fn keeps_todays_action_when_something_else_applies() {
    let archived = "is archived while the checkpoint";
    // Paused.
    let fixture = archived_at("plan");
    fixture.ok(&["stage", "pause", "--json", "--reason", "Lunch"]);
    let action = fixture.ok(&["next", "--json"])["next_valid_action"]["action"].clone();
    assert!(action.as_str().unwrap().contains("is paused"), "{action}");
    // Awaiting a human.
    fixture.ok(&["stage", "resume", "--json"]);
    fixture.ok(&["checkpoint", "--awaiting-human", "Scope decision"]);
    let action = fixture.ok(&["next", "--json"])["next_valid_action"]["action"].clone();
    assert!(
        action
            .as_str()
            .unwrap()
            .starts_with("Waiting for a human decision"),
        "{action}"
    );
    // A blocking bug at test.
    let fixture = archived_at("test");
    fixture.bug_md("BUG-0001", "blocking", "open", &[]);
    // A blocking bug stops only a session it is related to, so the session lists it.
    fixture.ok(&["checkpoint", "--bug", "BUG-0001"]);
    let action = fixture.ok(&["next", "--json"])["next_valid_action"]["action"].clone();
    assert!(
        action
            .as_str()
            .unwrap()
            .starts_with("Acceptance-blocking bugs are open (BUG-0001)"),
        "{action}"
    );
    // An archive whose terminal evidence does not authenticate.
    for stage in ["plan", "test"] {
        let fixture = archived_at(stage);
        fixture.write(".stub-validity", "corrupt-history\n");
        let next = fixture.ok(&["next", "--json"]);
        let action = next["next_valid_action"]["action"].as_str().unwrap();
        assert!(!action.contains(archived), "{stage}: {action}");
        let status = fixture.ok(&["status", "--json"]);
        assert_eq!(status["next_valid_action"], action, "{stage}");
    }
    // A side stage returns to its caller first.
    let fixture = archived_at("plan");
    fixture.ok(&["stage", "enter", "--json", "bugs", "--reason", "Triage"]);
    let action = fixture.ok(&["next", "--json"])["next_valid_action"]["action"].clone();
    assert!(
        action.as_str().unwrap().starts_with("Continue bugs"),
        "{action}"
    );
}

#[test]
fn next_shows_the_five_newest_decisions_with_kind_and_reason() {
    let fixture = Fixture::new();
    fixture.init();
    let none = fixture.ok(&["next", "--json"]);
    assert_eq!(none["decisions"], json!({"total": 0, "items": []}));
    assert!(text(&fixture, &["next"]).contains("Decisions: none"));

    let long = format!("failed: {} because the cache was cold", "x".repeat(4_000));
    let decisions = [
        "decided: an old decision because it is old".to_string(),
        "rejected: another old one".to_string(),
        "decided: lessons live in specs/<module>/context.md because SpecSync already briefs it"
            .to_string(),
        "2026-10-31: a dated entry because it has a date".to_string(),
        "an unprefixed entry".to_string(),
        long.clone(),
        "rejected: a structured decision schema because it needs a migration because PR #26 conflicts".to_string(),
    ];
    for decision in &decisions {
        fixture.ok(&["checkpoint", "--decision", decision]);
    }
    let stored = fixture.session()["decisions"].clone();
    assert_eq!(stored, json!(decisions), "stored strings are unchanged");

    let next = fixture.ok(&["next", "--json"]);
    let block = &next["decisions"];
    assert_eq!(block["total"], 7);
    let items = block["items"].as_array().unwrap();
    assert_eq!(items.len(), 5, "{block}");
    assert_eq!(
        items[0],
        json!({"kind": "rejected", "text": "a structured decision schema because it needs a migration", "reason": "PR #26 conflicts"})
    );
    assert_eq!(items[1]["kind"], "failed");
    let cut = items[1]["text"].as_str().unwrap();
    assert!(cut.ends_with(" [cut]"), "{cut:.80}");
    assert!(cut.len() <= 512 && cut.starts_with("xxxx"), "{}", cut.len());
    assert_eq!(items[1]["reason"], "the cache was cold");
    assert_eq!(
        items[2],
        json!({"kind": null, "text": "an unprefixed entry", "reason": null})
    );
    assert_eq!(
        items[3],
        json!({"kind": null, "text": "2026-10-31: a dated entry because it has a date", "reason": null})
    );
    assert_eq!(
        items[4],
        json!({"kind": "decided", "text": "lessons live in specs/<module>/context.md", "reason": "SpecSync already briefs it"})
    );

    let shown = text(&fixture, &["next"]);
    for line in [
        "Decisions (5 of 7, newest first):",
        "  rejected: a structured decision schema because it needs a migration (because PR #26 conflicts)",
        "  an unprefixed entry\n",
        "  2026-10-31: a dated entry because it has a date\n",
        "  decided: lessons live in specs/<module>/context.md (because SpecSync already briefs it)",
        " [cut] (because the cache was cold)",
    ] {
        assert!(shown.contains(line), "missing {line:?} in:\n{shown}");
    }
    assert!(!shown.contains("an old decision"), "{shown}");
    assert!(!shown.contains("another old one"), "{shown}");
}

/// B1 (REQ-cli-021): the latest failure lists each bug that links it by the
/// session-qualified form `bug add` stores (`<session>/<id>`, REQ-cli-023), while its
/// session is open and after the session is archived and the failure is a receipt of
/// its story.
#[test]
fn last_failure_names_a_bug_linking_it_by_its_session_qualified_id_open_and_archived() {
    let fixture = Fixture::new();
    fixture.init();
    let session = fixture.active_id();
    write_entry(
        &fixture,
        &observation("2026-11-10-fails-once", "failed", 3_000),
    );
    let added = fixture.ok(&[
        "bug",
        "add",
        "--title",
        "SYNTHETIC qualified link in next",
        "--symptom",
        "SYNTHETIC symptom of the latest failure",
        "--trigger",
        "SYNTHETIC trigger of the latest failure",
        "--expected",
        "SYNTHETIC pass",
        "--actual",
        "SYNTHETIC fail",
        "--environment",
        "local",
        "--observation",
        "2026-11-10-fails-once",
    ]);
    let bug = added["id"].as_str().unwrap().to_string();
    let record = fixture.read(&format!(".chough/bugs/{bug}.md"));
    assert!(
        record.contains(&format!("evidence: [{session}/2026-11-10-fails-once]")),
        "{record}"
    );
    let linked = json!({"total": 1, "items": [{"id": bug, "status": "open"}]});
    let next = fixture.ok(&["next", "--json"]);
    assert_eq!(
        next["last_failure"]["id"], "2026-11-10-fails-once",
        "{next:#}"
    );
    assert_eq!(next["last_failure"]["bugs"], linked, "open: {next:#}");

    fixture.commit("the session and its bug");
    fixture.ok(&["session", "close", &session, "--reason", "SYNTHETIC closed"]);
    fixture.ok(&[
        "session",
        "new",
        "after",
        "--objective",
        "SYNTHETIC the next piece of work",
    ]);
    let next = fixture.ok(&["next", "--json"]);
    assert_eq!(
        next["last_failure"]["id"], "2026-11-10-fails-once",
        "{next:#}"
    );
    assert_eq!(next["last_failure"]["bugs"], linked, "archived: {next:#}");
}

#[test]
fn next_names_the_latest_failed_observation_by_recorded_time_with_its_bugs() {
    let fixture = Fixture::new();
    fixture.init();
    let next = fixture.ok(&["next", "--json"]);
    assert_eq!(next["last_failure"], Value::Null);
    assert!(text(&fixture, &["next"]).contains("Last failure: none"));

    // Passed and not-run records never count, however recent.
    write_entry(
        &fixture,
        &observation("2026-11-10-passed-late", "passed", 9_000),
    );
    write_entry(
        &fixture,
        &observation("2026-11-10-not-run-late", "not-run", 9_500),
    );
    assert_eq!(fixture.ok(&["next", "--json"])["last_failure"], Value::Null);

    // Recorded times disagree with file names and modification times: the name that
    // sorts last and the newest file are the oldest failures.
    write_entry(
        &fixture,
        &observation("2026-11-10-m-latest", "failed", 3_000),
    );
    write_entry(
        &fixture,
        &observation("2026-11-10-a-middle", "failed", 2_000),
    );
    write_entry(
        &fixture,
        &observation("2026-11-10-z-oldest", "failed", 1_000),
    );
    let evidence = evidence_dir(&fixture);
    set_mtime(&evidence.join("2026-11-10-m-latest.md"), 1_000_000);
    set_mtime(&evidence.join("2026-11-10-a-middle.md"), 2_000_000);
    set_mtime(&evidence.join("2026-11-10-z-oldest.md"), 3_000_000);
    // Four bugs link the latest failure, by their evidence or a regression baseline;
    // one links an older failure only.
    fixture.bug_md(
        "BUG-0001",
        "in-scope",
        "fix-pending-verification",
        &["2026-11-10-m-latest"],
    );
    fixture.bug_md("BUG-0002", "in-scope", "open", &["2026-11-10-m-latest"]);
    fixture.bug_md("BUG-0003", "in-scope", "verified", &[]);
    let baseline = ".chough/bugs/BUG-0003.md";
    fixture.write(
        baseline,
        &fixture.read(baseline).replace(
            "receipts: []\n",
            "receipts: []\nregression_baseline: 2026-11-10-m-latest\n",
        ),
    );
    fixture.bug_md(
        "BUG-0004",
        "out-of-scope",
        "open",
        &["2026-11-10-a-middle", "2026-11-10-m-latest"],
    );
    fixture.bug_md("BUG-0005", "in-scope", "open", &["2026-11-10-z-oldest"]);

    let next = fixture.ok(&["next", "--json"]);
    assert_eq!(
        next["last_failure"],
        json!({
            "id": "2026-11-10-m-latest",
            "observed_at_unix_seconds": 3_000,
            "summary": "fixture observation 2026-11-10-m-latest",
            "bugs": {"total": 4, "items": [
                {"id": "BUG-0001", "status": "fix-pending-verification"},
                {"id": "BUG-0002", "status": "open"},
                {"id": "BUG-0003", "status": "verified"},
            ]},
        })
    );
    let shown = text(&fixture, &["next"]);
    for line in [
        "Last failure: 2026-11-10-m-latest at 1970-01-01T00:50:00Z: fixture observation 2026-11-10-m-latest",
        "  Linked bugs: BUG-0001 fix-pending-verification, BUG-0002 open, BUG-0003 verified (3 of 4)",
    ] {
        assert!(shown.contains(line), "missing {line:?} in:\n{shown}");
    }

    // A tie on recorded time goes to the greater observation ID; an unlinked failure
    // shows no bugs. A long summary is cut.
    let mut tie = observation("2026-11-10-n-tie", "failed", 3_000);
    tie["summary"] = json!("s".repeat(2_000));
    write_entry(&fixture, &tie);
    set_mtime(&evidence.join("2026-11-10-n-tie.md"), 10);
    let next = fixture.ok(&["next", "--json"]);
    let failure = &next["last_failure"];
    assert_eq!(failure["id"], "2026-11-10-n-tie");
    assert_eq!(failure["bugs"], json!({"total": 0, "items": []}));
    let summary = failure["summary"].as_str().unwrap();
    assert!(
        summary.len() <= 512 && summary.ends_with(" [cut]"),
        "{}",
        summary.len()
    );
    let shown = text(&fixture, &["next"]);
    assert!(
        shown.contains("Last failure: 2026-11-10-n-tie at 1970-01-01T00:50:00Z: sss"),
        "{shown}"
    );
    assert!(shown.contains("  Linked bugs: none"), "{shown}");
}

#[test]
fn next_searches_a_context_md_larger_than_4_mib() {
    let fixture = Fixture::new();
    fixture.init();
    // Native spec files have no size bound (REQ-cli-034): past 4 MiB the Lessons
    // heading is still found, CRLF included, and a file without one says so.
    let line = "Filler line for a large native context file.\r\n";
    let filler = line.repeat(4 * 1_048_576 / line.len() + 2);
    assert!(filler.len() > 4 * 1_048_576);
    let filler_lines = filler.matches('\n').count();
    fixture.write(
        "specs/cli/context.md",
        &format!("{filler}## Lessons\r\n\r\nSECRET-LESSON-TEXT\r\n"),
    );
    fixture.write("specs/docs/context.md", &filler);
    let mut session = fixture.session();
    session["modules"] = json!(["cli", "docs"]);
    write_session(&fixture, &session);
    let next = fixture.ok(&["next", "--json"]);
    assert_eq!(
        next["lessons"]["sources"],
        json!({"total": 2, "items": [
            {"module": "cli", "path": "specs/cli/context.md", "section_line": filler_lines + 1, "note": null},
            {"module": "docs", "path": "specs/docs/context.md", "section_line": null, "note": "no Lessons section"},
        ]})
    );
    assert!(!next.to_string().contains("SECRET-LESSON-TEXT"));
}

#[test]
fn next_points_to_the_lesson_source_and_counts_archived_bundles() {
    let fixture = Fixture::new();
    fixture.init();
    let next = fixture.ok(&["next", "--json"]);
    assert_eq!(
        next["lessons"],
        json!({
            "sources": {"total": 1, "items": [
                {"module": "cli", "path": "specs/cli/context.md", "section_line": null, "note": "missing"},
            ]},
            "archived_bundles": {"total": 0, "items": []},
        })
    );

    fixture.write(
        "specs/cli/context.md",
        "# CLI context\n\n## Decisions\n\nKeep it small.\n\n## Lessons\n\nSECRET-LESSON-TEXT\n",
    );
    fixture.write(
        "specs/docs/context.md",
        "# Docs context\n\n## Lessons learned elsewhere\n\nSECRET-LESSON-TEXT\n",
    );
    fixture.write(
        "specs/native/context.md",
        "# Native\n\n## Lessons\n\nSECRET-LESSON-TEXT\n",
    );
    fixture.write("specs/native/native.3md", "SECRET-LESSON-TEXT\n");
    let mut session = fixture.session();
    session["modules"] = json!(["cli", "docs", "ghost", "native"]);
    write_session(&fixture, &session);
    // Seven archived bundles written out of order, and an archive without one.
    for day in [3, 7, 1, 5, 2, 6, 4] {
        let dir = format!(".specsync/archive/changes/2026-10-0{day}-change-{day}");
        fixture.write(&format!("{dir}/lesson-bundle.md"), "SECRET-LESSON-TEXT\n");
        fixture.write(
            &format!("{dir}/finalization.json"),
            &json!({"change_id": format!("change-{day}"), "timestamp": 1_790_000_000 + day})
                .to_string(),
        );
    }
    fixture.write(
        ".specsync/archive/changes/2026-10-09-no-bundle/change.md",
        "# No bundle\n",
    );

    let raw = text(&fixture, &["next", "--json"]);
    let next: Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(
        next["lessons"],
        json!({
            "sources": {"total": 4, "items": [
                {"module": "cli", "path": "specs/cli/context.md", "section_line": 7, "note": null},
                {"module": "docs", "path": "specs/docs/context.md", "section_line": null, "note": "no Lessons section"},
                {"module": "ghost", "path": "specs/ghost/context.md", "section_line": null, "note": "missing"},
                {"module": "native", "path": "specs/native/native.3md", "section_line": null, "note": null},
            ]},
            "archived_bundles": {"total": 7, "items": [
                ".specsync/archive/changes/2026-10-07-change-7/lesson-bundle.md",
                ".specsync/archive/changes/2026-10-06-change-6/lesson-bundle.md",
                ".specsync/archive/changes/2026-10-05-change-5/lesson-bundle.md",
            ]},
        })
    );
    let shown = text(&fixture, &["next"]);
    for line in [
        "Lesson sources (4 of 4 modules):",
        "  cli: specs/cli/context.md (## Lessons at line 7)",
        "  docs: specs/docs/context.md (no Lessons section)",
        "  ghost: specs/ghost/context.md (missing)",
        "  native: specs/native/native.3md\n",
        "Archived lesson bundles (3 of 7, newest first):",
        "  .specsync/archive/changes/2026-10-07-change-7/lesson-bundle.md",
    ] {
        assert!(shown.contains(line), "missing {line:?} in:\n{shown}");
    }
    assert!(!shown.contains("2026-10-04-change-4"), "{shown}");
    assert!(!raw.contains("SECRET-LESSON-TEXT"), "{raw}");
    assert!(!shown.contains("SECRET-LESSON-TEXT"), "{shown}");
    // Nothing is written: no fold state, ledger or index.
    assert!(!fixture.exists(".chough/lessons"));

    // A symlinked module directory or archive is not a source: the module gets a note
    // and the archive no bundles, and `next` still answers.
    #[cfg(unix)]
    {
        let elsewhere = tempfile::tempdir().unwrap();
        std::fs::write(elsewhere.path().join("context.md"), "## Lessons\n").unwrap();
        std::os::unix::fs::symlink(elsewhere.path(), fixture.root().join("specs/ghost")).unwrap();
        std::fs::rename(
            fixture.root().join(".specsync/archive/changes"),
            fixture.root().join(".specsync/archive/real"),
        )
        .unwrap();
        std::os::unix::fs::symlink(
            fixture.root().join(".specsync/archive/real"),
            fixture.root().join(".specsync/archive/changes"),
        )
        .unwrap();
        let next = fixture.ok(&["next", "--json"]);
        let ghost = &next["lessons"]["sources"]["items"][2];
        assert_eq!(ghost["path"], "specs/ghost/context.md", "{ghost}");
        assert_eq!(ghost["section_line"], Value::Null, "{ghost}");
        let note = ghost["note"].as_str().unwrap();
        assert!(note.starts_with("cannot be read: symlink"), "{note}");
        let bundles = &next["lessons"]["archived_bundles"];
        assert_eq!(bundles["total"], 0, "{bundles}");
        assert_eq!(bundles["items"], json!([]), "{bundles}");
        let note = bundles["note"].as_str().unwrap();
        assert!(note.starts_with("cannot be read: "), "{note}");
        let shown = text(&fixture, &["next"]);
        assert!(shown.contains("  ghost: specs/ghost/context.md (cannot be read: symlink"));
        assert!(
            shown.contains(&format!("Archived lesson bundles: {note}")),
            "{shown}"
        );
    }
}

/// Review of #78 (non-blocking): one symlinked archive directory makes `library index`
/// refuse, and `next` surfaces that same error for the archived bundles instead of
/// silently listing none. SYNTHETIC archives.
#[cfg(unix)]
#[test]
fn next_surfaces_the_error_library_index_refuses_a_symlinked_archive_with() {
    let fixture = Fixture::new();
    fixture.init();
    let base = ".specsync/archive/changes/2026-11-03";
    fixture.write(
        &format!("{base}-a/finalization.json"),
        &json!({"change_id": "a", "timestamp": 100}).to_string(),
    );
    fixture.write(&format!("{base}-a/lesson-bundle.md"), "SYNTHETIC lesson\n");
    let elsewhere = tempfile::tempdir().unwrap();
    std::fs::write(
        elsewhere.path().join("finalization.json"),
        json!({"change_id": "b", "timestamp": 200}).to_string(),
    )
    .unwrap();
    std::os::unix::fs::symlink(elsewhere.path(), fixture.root().join(format!("{base}-b"))).unwrap();
    let refused = fixture.fails(&["library", "index"]);
    let next = fixture.ok(&["next", "--json"]);
    let bundles = &next["lessons"]["archived_bundles"];
    assert_eq!(bundles["total"], 0, "{bundles}");
    assert_eq!(bundles["items"], json!([]), "{bundles}");
    let note = bundles["note"].as_str().unwrap();
    let error = note.strip_prefix("cannot be read: ").unwrap();
    assert!(error.contains("symlink"), "{note}");
    assert!(
        refused.contains(error),
        "next: {note}\nlibrary index: {refused}"
    );
}

/// Issue 74: `next` names the newest 3 lesson bundles by finalization timestamp, then
/// directory, the same archives whose bundles `chough library index` links (KNOW-8), not
/// the newest by directory name.
#[test]
fn next_lists_the_newest_three_bundles_by_finalization_like_the_librarian() {
    let fixture = Fixture::new();
    fixture.init();
    // Same-day SYNTHETIC archives finalized in cycle order 1 to 6, whose slug order
    // differs from that order; "zzz-unfinalized" has no finalization.json.
    let cycles = [
        "enforce-rules",
        "preserve-history",
        "protect-secrets",
        "add-bounded-pagination",
        "search-messages",
        "export-chats",
    ];
    for (index, slug) in cycles.iter().enumerate() {
        let dir = format!(".specsync/archive/changes/2026-11-03-{slug}");
        fixture.write(
            &format!("{dir}/finalization.json"),
            &json!({"change_id": slug, "timestamp": 1_793_700_000 + 600 * index as u64})
                .to_string(),
        );
        fixture.write(
            &format!("{dir}/verification.json"),
            "{\"acceptance_manifest\":{\"entries\":[]}}\n",
        );
        fixture.write(&format!("{dir}/lesson-bundle.md"), "SYNTHETIC lesson\n");
    }
    fixture.write(
        ".specsync/archive/changes/2026-11-03-zzz-unfinalized/lesson-bundle.md",
        "SYNTHETIC lesson\n",
    );

    let next = fixture.ok(&["next", "--json"]);
    let path = |slug: &str| format!(".specsync/archive/changes/2026-11-03-{slug}/lesson-bundle.md");
    assert_eq!(
        next["lessons"]["archived_bundles"],
        json!({"total": 6, "items": [
            path("export-chats"),
            path("search-messages"),
            path("add-bounded-pagination"),
        ]})
    );
    let shown = text(&fixture, &["next"]);
    assert!(
        shown.contains(&format!(
            "Archived lesson bundles (3 of 6, newest first):\n  {}\n  {}\n  {}\n",
            path("export-chats"),
            path("search-messages"),
            path("add-bounded-pagination")
        )),
        "{shown}"
    );

    // The knowledge index links the same three bundles, and no older one.
    fixture.ok(&["library", "index"]);
    let index = fixture.read("knowledge/index.md");
    for (slug, linked) in [
        ("export-chats", true),
        ("search-messages", true),
        ("add-bounded-pagination", true),
        ("protect-secrets", false),
        ("preserve-history", false),
        ("enforce-rules", false),
    ] {
        assert_eq!(
            index.contains(&format!("- [{slug}](../{})\n", path(slug))),
            linked,
            "{slug} in {index}"
        );
    }
}

/// Review of #78: `next` reads the hot archives with the librarian's own rule, so the
/// newest archive without a lesson bundle is shown as missing, and hidden directories,
/// archives without a readable finalization naming their change, and invalid records
/// are not counted. SYNTHETIC archives.
#[test]
fn next_and_the_librarian_pick_the_same_hot_archives_when_a_bundle_is_missing() {
    let fixture = Fixture::new();
    fixture.init();
    let base = ".specsync/archive/changes/2026-11-03";
    let archive = |dir: &str, finalization: Option<&str>, bundle: bool| {
        if let Some(finalization) = finalization {
            fixture.write(&format!("{base}-{dir}/finalization.json"), finalization);
        }
        fixture.write(
            &format!("{base}-{dir}/verification.json"),
            "{\"acceptance_manifest\":{\"entries\":[]}}\n",
        );
        if bundle {
            fixture.write(
                &format!("{base}-{dir}/lesson-bundle.md"),
                "SYNTHETIC lesson\n",
            );
        }
    };
    let record =
        |id: &str, timestamp: Value| json!({"change_id": id, "timestamp": timestamp}).to_string();
    archive("d", Some(&record("d", json!(300))), false);
    archive("b", Some(&record("b", json!(200))), true);
    archive("c", Some(&record("c", json!(200))), true);
    archive("a", Some(&record("a", json!(100))), true);
    archive("e", Some(&record("e", json!(50))), true);
    archive("f", Some(&record("f", json!("bad"))), true);
    archive("g", Some(&record("another", json!(400))), true);
    archive("h", None, true);
    archive("i", Some("{not json"), true);
    fixture.write(
        ".specsync/archive/changes/.hidden-z/finalization.json",
        &record("z", json!(5000)),
    );
    fixture.write(
        ".specsync/archive/changes/.hidden-z/lesson-bundle.md",
        "SYNTHETIC lesson\n",
    );

    let next = fixture.ok(&["next", "--json"]);
    assert_eq!(
        next["lessons"]["archived_bundles"],
        json!({"total": 6, "items": [
            format!("{base}-d/lesson-bundle.md (missing)"),
            format!("{base}-c/lesson-bundle.md"),
            format!("{base}-b/lesson-bundle.md"),
        ]})
    );
    let shown = text(&fixture, &["next"]);
    assert!(
        shown.contains(&format!(
            "Archived lesson bundles (3 of 6, newest first):\n  {base}-d/lesson-bundle.md (missing)\n  {base}-c/lesson-bundle.md\n  {base}-b/lesson-bundle.md\n"
        )),
        "{shown}"
    );

    // The knowledge index names the same three, d's bundle as missing, and not a.
    fixture.ok(&["library", "index"]);
    let index = fixture.read("knowledge/index.md");
    assert!(
        index.contains(&format!("- d: `{base}-d/lesson-bundle.md` (missing)\n")),
        "{index}"
    );
    for slug in ["c", "b"] {
        assert!(
            index.contains(&format!("- [{slug}](../{base}-{slug}/lesson-bundle.md)\n")),
            "{slug} in {index}"
        );
    }
    assert!(!index.contains(&format!("{base}-a/")), "{index}");
}

/// Render a 0.5.x-shaped checkpoint JSON into the active session's session.md
/// (front matter plus body sections), keeping its id and Timeline, and return the
/// bytes written.
fn write_session(fixture: &Fixture, session: &Value) -> String {
    let file = fixture.session_file();
    let existing = fixture.read(&file);
    let text = render_session(&existing, session);
    fixture.write(&file, &text);
    text
}

/// The session.md bytes for a 0.5.x-shaped checkpoint JSON, given the active session's
/// current file (its id and Timeline are kept).
fn render_session(existing: &str, session: &Value) -> String {
    let id = existing
        .lines()
        .find_map(|line| line.strip_prefix("id: "))
        .unwrap()
        .to_string();
    let timeline = existing
        .split("\n## Timeline\n")
        .nth(1)
        .unwrap_or("")
        .to_string();
    let scalar = |value: &Value| value.as_str().unwrap_or_default().to_string();
    let list = |value: &Value| -> String {
        let items: Vec<&str> = value
            .as_array()
            .map(|all| all.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default();
        format!("[{}]", items.join(", "))
    };
    let mut front = format!("---\nkind: session\nid: {id}\naliases: []\n");
    front.push_str(&format!("objective: {}\n", scalar(&session["objective"])));
    front.push_str(&format!(
        "intent_scope: {}\n",
        scalar(&session["intent_scope"])
    ));
    front.push_str(&format!("modules: {}\n", list(&session["modules"])));
    let status = scalar(&session["stage"]["status"]);
    front.push_str(&format!(
        "stage: {}\n",
        scalar(&session["stage"]["current"])
    ));
    front.push_str(&format!(
        "stage_status: {}\n",
        if status.is_empty() { "active" } else { &status }
    ));
    front.push_str(&format!(
        "iteration: {}\n",
        session["stage"]["iteration"].as_u64().unwrap_or(1)
    ));
    front.push_str("callers: []\npr: \"\"\n");
    front.push_str(&format!(
        "native_change: \"{}\"\n",
        scalar(&session["native_change"])
    ));
    for key in ["criteria", "requirements", "cases", "design", "files"] {
        front.push_str(&format!("{key}: {}\n", list(&session["references"][key])));
    }
    for key in ["observations", "bugs", "blockers"] {
        front.push_str(&format!("{key}: {}\n", list(&session[key])));
    }
    let gates = session["awaiting_human"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    if gates.is_empty() {
        front.push_str("waiting_on_human: []\n");
    } else {
        front.push_str("waiting_on_human:\n");
        for gate in &gates {
            front.push_str(&format!(
                "  - gate: {}\n    holds: intent\n    opened: 2026-01-01T00:00:00Z\n",
                gate.as_str().unwrap()
            ));
        }
    }
    front.push_str("run_consents: []\n");
    front.push_str(&format!("next: {}\n", scalar(&session["next_action"])));
    let items = |key: &str| -> String {
        session[key]
            .as_array()
            .map(|all| {
                all.iter()
                    .filter_map(Value::as_str)
                    .map(|item| format!("- {item}\n"))
                    .collect()
            })
            .unwrap_or_default()
    };
    format!(
        "{}---\n# {}\n\n## Goal\n\n{}\n\n## Where it stands\n\n{}\n## Decisions and why\n\n{}\n## What was verified\n\n## Open threads\n\n{}\n## Timeline\n{}",
        front,
        scalar(&session["objective"]),
        scalar(&session["objective"]),
        items("completed"),
        items("decisions"),
        items("open_questions"),
        timeline
    )
}

#[cfg(unix)]
#[test]
fn handoff_blocks_stay_within_the_cap_and_are_byte_identical() {
    let fixture = Fixture::new();
    fixture.stubs();
    fixture.native("approved");
    fixture.init();
    fixture.ok(&["checkpoint", "--native-change", "large-handoff"]);
    fixture.no_spec_approval("large-handoff");
    fixture.write(".gitignore", ".stub-*\n");
    fixture.commit("fixture");

    // 500 referenced stale observations, each referenced by four bugs.
    let stale: Vec<String> = (0..500)
        .map(|index| format!("2026-11-10-stale-{index:03}"))
        .collect();
    for id in &stale {
        write_entry(&fixture, &observation(id, "passed", 1_700_000_000));
    }
    let linked: Vec<&str> = stale.iter().map(String::as_str).collect();
    for index in 1..=4 {
        fixture.bug_md(&format!("BUG-{index:04}"), "in-scope", "open", &linked);
    }
    // 200 more observations, 100 failed; the latest recorded failure is fail-037.
    for index in 0..100_u64 {
        write_entry(
            &fixture,
            &observation(
                &format!("2026-11-10-pass-{index:03}"),
                "passed",
                1_800_000_000 + index,
            ),
        );
        let observed = if index == 37 {
            1_900_000_000
        } else {
            1_800_000_000 + index
        };
        let mut failed = observation(&format!("2026-11-10-fail-{index:03}"), "failed", observed);
        failed["summary"] = json!(format!("failure {index:03} {}", "f".repeat(4_000)));
        write_entry(&fixture, &failed);
    }
    // 40 bugs link the latest failure.
    for index in 5..45 {
        fixture.bug_md(
            &format!("BUG-{index:04}"),
            "in-scope",
            "open",
            &["2026-11-10-fail-037"],
        );
    }
    // 40 archived bundles and 16 modules.
    for index in 0..40 {
        let dir = format!(
            ".specsync/archive/changes/2026-{:02}-{:02}-change-with-a-long-descriptive-name-{index:02}",
            index / 28 + 1,
            index % 28 + 1
        );
        fixture.write(&format!("{dir}/lesson-bundle.md"), "bundle\n");
        fixture.write(
            &format!("{dir}/finalization.json"),
            &json!({
                "change_id": format!("change-with-a-long-descriptive-name-{index:02}"),
                "timestamp": 1_790_000_000 + index,
            })
            .to_string(),
        );
    }
    let modules: Vec<String> = (0..16).map(|index| format!("module-{index:02}")).collect();
    for module in &modules {
        fixture.write(
            &format!("specs/{module}/context.md"),
            "# Context\n\n## Lessons\n\nA lesson.\n",
        );
    }
    // REQ-cli-021 AC1 at its full shape (#125, D9; DRIVE-14): 50 decisions, 40 gates
    // and 40 blockers of 4,096 bytes each, which the 1 MiB checkpoint cap holds.
    let sized = |prefix: &str, index: usize| {
        let mut text = format!("{prefix} {index:02} ");
        text.push_str(&"w".repeat(4_096 * 3 / 4));
        text.push_str(" because ");
        text.push_str(&"r".repeat(4_096 - text.len()));
        text
    };
    let list = |prefix: &str, count: usize| -> Vec<String> {
        (0..count).map(|index| sized(prefix, index)).collect()
    };
    let mut session = fixture.session();
    session["modules"] = json!(modules);
    session["decisions"] = json!(list("decided:", 50));
    session["awaiting_human"] = json!(list("Gate", 40));
    session["blockers"] = json!(list("Blocker", 40));
    session["observations"] = json!(["2026-11-10-stale-000"]);
    let session_text = write_session(&fixture, &session);
    assert!(
        session_text.len() > 130 * 4_096 && session_text.len() <= common::CHECKPOINT_CAP,
        "{}",
        session_text.len()
    );
    fixture.write(".stub-count", "");

    let raw = text(&fixture, &["next", "--json"]);
    assert_eq!(fixture.native_calls(), 1);
    let shown = text(&fixture, &["next"]);
    assert_eq!(fixture.native_calls(), 1);
    assert!(raw.len() <= NEXT_LIMIT, "JSON form is {} bytes", raw.len());
    assert!(
        shown.len() <= NEXT_LIMIT,
        "text form is {} bytes",
        shown.len()
    );
    let next: Value = serde_json::from_str(&raw).unwrap();
    assert_eq!(next["schema_version"], 1);
    assert_eq!(next["truncated"], true);
    assert_eq!(next["decisions"]["total"], 50);
    assert_eq!(next["last_failure"]["id"], "2026-11-10-fail-037");
    assert_eq!(
        next["last_failure"]["observed_at_unix_seconds"],
        1_900_000_000_u64
    );
    assert_eq!(next["last_failure"]["bugs"]["total"], 40);
    assert_eq!(next["lessons"]["sources"]["total"], 16);
    assert_eq!(next["lessons"]["archived_bundles"]["total"], 40);
    // The 500 stale ones and the latest failure, which 40 bugs reference.
    assert_eq!(next["observations"]["needs_attention_total"], 501);
    assert_eq!(next["awaiting_human"]["total"], 40);
    assert_eq!(next["blockers"]["total"], 40);
    for (list, bound) in [
        (&next["decisions"]["items"], 5),
        (&next["last_failure"]["bugs"]["items"], 3),
        (&next["lessons"]["sources"]["items"], 10),
        (&next["lessons"]["archived_bundles"]["items"], 3),
        (&next["awaiting_human"]["items"], 10),
        (&next["blockers"]["items"], 10),
        (&next["observations"]["items"], 10),
    ] {
        assert!(list.as_array().unwrap().len() <= bound, "{list}");
    }
    let mut found = vec![];
    strings(&next, &mut found);
    for value in &found {
        let outside = outside_commands(value);
        assert!(outside.len() <= 512, "{} bytes: {value:.80}", outside.len());
    }
    for total in [
        "Decisions (",
        " of 50, newest first):",
        "Last failure: 2026-11-10-fail-037 at 2030-03-17T17:46:40Z: failure 037",
        " of 40)",
        " of 16 modules):",
        "Archived lesson bundles (",
        "Output truncated at 16384 bytes",
    ] {
        assert!(shown.contains(total), "missing {total:?} in:\n{shown}");
    }

    // Byte-identical across runs, and after every record's modification time changes.
    assert_eq!(text(&fixture, &["next", "--json"]), raw);
    assert_eq!(text(&fixture, &["next"]), shown);
    let mut stamp = 4_000_000_u64;
    let session_dir = format!(".chough/sessions/{}", fixture.active_id());
    let evidence = format!("{session_dir}/evidence");
    for directory in [
        evidence.as_str(),
        ".chough/bugs",
        session_dir.as_str(),
        ".chough",
    ] {
        let mut entries: Vec<_> = std::fs::read_dir(fixture.root().join(directory))
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.is_file())
            .collect();
        entries.sort();
        entries.reverse();
        for path in entries {
            set_mtime(&path, stamp);
            stamp += 7;
        }
    }
    for module in &modules {
        set_mtime(
            &fixture.root().join(format!("specs/{module}/context.md")),
            stamp,
        );
        stamp = stamp.saturating_sub(11);
    }
    assert_eq!(text(&fixture, &["next", "--json"]), raw);
    assert_eq!(text(&fixture, &["next"]), shown);
    assert_eq!(fixture.native_calls(), 4, "one native read per run");
}

/// The report fixture's artifact: a raw log in the machine-local store (REQ-records-005),
/// outside the snapshot's inputs like every `.chough/` file.
const REPORT_INPUT: &str = ".chough/local/logs/report-input.log";

/// A portable report fixture with both legacy and slug case definitions. The
/// observations are synthetic records, so no product test or native approval is
/// implied by their passed outcome.
fn read_budget_fixture(with_cases: bool) -> Fixture {
    use sha2::{Digest, Sha256};
    let fixture = Fixture::new();
    fixture.init();
    if with_cases {
        let mut definitions = "profile = \"chough-testing/1\"\nmodule = \"cli\"\n".to_string();
        for id in ["TC-cli-0001", "TC-cli-report-slug"] {
            definitions.push_str(&format!(
                r#"
[[case]]
id = "{id}"
title = "A case"
status = "active"
track = "functional"
method = "automated"
criteria = ["LIFE-3"]
requirements = ["REQ-cli-001"]
environments = ["local"]
artifacts = ["test-log"]
expected = ["reported"]
[case.bind]
adapter = "command"
argv = ["unused-test-fixture"]
expect_output = ["reported"]
"#
            ));
        }
        fixture.write(".chough/cases/cli.cases.toml", &definitions);
    }
    fixture.write(REPORT_INPUT, "artifact\n");
    fixture.write(
        ".specsync/changes/observed/plan.md",
        "A native source artifact, without configured native tools.\n",
    );
    fixture.commit("fixed report inputs");
    let cases = if with_cases {
        fixture.ok(&["cases", "list"])["cases"]
            .as_array()
            .unwrap()
            .iter()
            .map(|case| json!({"id": case["id"], "digest": case["digest"]}))
            .collect::<Vec<_>>()
    } else {
        vec![]
    };
    let snapshot = fixture.ok(&["status"])["snapshot"].clone();
    let fingerprint = format!("{:x}", Sha256::digest(b"artifact\n"));
    let mut refs = vec!["checkpoint".to_string()];
    for index in 0..12 {
        let id = format!("2026-11-10-report-observation-{index}");
        let record = json!({
            "schema_version": 2,
            "id": id,
            "criteria": ["LIFE-3"],
            "requirements": ["REQ-cli-001"],
            "contracts": ["specs/cli/cli.spec.md"],
            "kind": "dry-run",
            "outcome": "passed",
            "environment": "local",
            "summary": "Synthetic report input, not an executed product check",
            "artifacts": [REPORT_INPUT],
            "artifact_fingerprints": {REPORT_INPUT: fingerprint},
            "observed_at_unix_seconds": 1,
            "snapshot": snapshot,
            "provenance": "synthetic test record",
            "cases": cases,
        });
        write_entry(&fixture, &record);
        refs.extend(["--observation".to_string(), id]);
    }
    fixture.ok(&refs.iter().map(String::as_str).collect::<Vec<_>>());
    fixture
}

fn traced_report(fixture: &Fixture, args: &[&str], trace: bool) -> std::process::Output {
    std::process::Command::new(env!("CARGO_BIN_EXE_chough"))
        .arg("--root")
        .arg(fixture.root())
        .args(args)
        .env("CHOUGH_TRACE", if trace { "1" } else { "0" })
        .output()
        .unwrap()
}

fn report_records(fixture: &Fixture) -> std::collections::BTreeMap<String, Vec<u8>> {
    fn collect(
        root: &std::path::Path,
        path: &std::path::Path,
        records: &mut std::collections::BTreeMap<String, Vec<u8>>,
    ) {
        if path.is_dir() {
            for entry in std::fs::read_dir(path).unwrap() {
                collect(root, &entry.unwrap().path(), records);
            }
        } else if path.is_file() {
            records.insert(
                path.strip_prefix(root)
                    .unwrap()
                    .to_string_lossy()
                    .into_owned(),
                std::fs::read(path).unwrap(),
            );
        }
    }
    let mut records = std::collections::BTreeMap::new();
    for name in [".chough", ".specsync"] {
        collect(fixture.root(), &fixture.root().join(name), &mut records);
    }
    records
}

#[test]
fn report_case_reads_are_shared_across_observations_and_references() {
    let fixture = read_budget_fixture(true);
    for (args, lookups) in [
        (vec!["status", "--environment", "local"], 48),
        (vec!["next", "--environment", "local", "--json"], 24),
    ] {
        let before = report_records(&fixture);
        let output = traced_report(&fixture, &args, true);
        assert!(output.status.success());
        let trace = String::from_utf8(output.stderr).unwrap();
        assert_eq!(trace.matches("case-suite loads=").count(), 1, "{trace}");
        assert!(
            trace.contains(&format!(
                "case-suite loads=1 lookups={lookups} unique_ids=2"
            )),
            "{trace}"
        );
        assert_eq!(trace.matches("phase case-suite ").count(), 1, "{trace}");
        let report: Value = serde_json::from_slice(&output.stdout).unwrap();
        if args[0] == "status" {
            assert!(
                report["observations"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|row| { row["freshness"] == "current-observation" })
            );
            assert!(
                report["observation_references"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|row| { row["label"] == "current" })
            );
        } else {
            assert_eq!(report["observations"]["referenced_current"], 12);
        }
        assert_eq!(before, report_records(&fixture));
    }
}

#[test]
fn report_case_reads_are_lazy_when_observations_have_no_case_binding() {
    let fixture = read_budget_fixture(false);
    // A malformed unrelated definition must remain unconsulted without a binding.
    fixture.write(".chough/cases/cli.cases.toml", "not TOML");
    for command in ["status", "next"] {
        let output = traced_report(&fixture, &[command, "--environment", "local"], true);
        assert!(output.status.success());
        let trace = String::from_utf8(output.stderr).unwrap();
        assert!(
            trace.contains("case-suite loads=0 lookups=0 unique_ids=0"),
            "{trace}"
        );
        assert!(!trace.contains("phase case-suite "), "{trace}");
    }
}

fn report_freshness(fixture: &Fixture, environment: &str) -> String {
    let report = fixture.ok(&["status", "--environment", environment]);
    let records = report["observations"].as_array().unwrap();
    let state = records[0]["freshness"].as_str().unwrap();
    assert!(records.iter().all(|row| row["freshness"] == state));
    state.to_string()
}

#[test]
fn report_read_context_does_not_survive_the_next_request() {
    let fixture = read_budget_fixture(true);
    let original = fixture.read(".chough/cases/cli.cases.toml");
    assert_eq!(report_freshness(&fixture, "local"), "current-observation");
    fixture.write(
        ".chough/cases/cli.cases.toml",
        &original.replace("reported", "changed"),
    );
    assert_eq!(report_freshness(&fixture, "local"), "stale-case-definition");
    fixture.write(".chough/cases/cli.cases.toml", &original);
    assert_eq!(report_freshness(&fixture, "local"), "current-observation");
    fixture.write(REPORT_INPUT, "changed\n");
    assert_eq!(report_freshness(&fixture, "local"), "stale-artifact");
    fixture.write(REPORT_INPUT, "artifact\n");
    assert_eq!(report_freshness(&fixture, "another"), "stale-environment");
    fixture.write("src/input.txt", "changed\n");
    assert_eq!(
        report_freshness(&fixture, "local"),
        "stale-revision-or-inputs"
    );
    fixture.write("src/input.txt", "first version\n");
    assert_eq!(report_freshness(&fixture, "local"), "current-observation");
    fixture.write(".specsync/changes/observed/plan.md", "changed\n");
    assert_eq!(
        report_freshness(&fixture, "local"),
        "stale-revision-or-inputs"
    );
}

#[test]
fn report_traces_preserve_stdout_exit_results_and_managed_records() {
    let fixture = read_budget_fixture(true);
    for args in [
        vec!["status", "--environment", "local"],
        vec!["next", "--environment", "local"],
        vec!["next", "--environment", "local", "--json"],
    ] {
        let before = report_records(&fixture);
        let quiet = traced_report(&fixture, &args, false);
        let traced = traced_report(&fixture, &args, true);
        assert!(quiet.status.success());
        assert_eq!(quiet.status.code(), traced.status.code());
        assert_eq!(quiet.stdout, traced.stdout);
        assert_eq!(quiet.stderr, b"");
        let trace = String::from_utf8(traced.stderr).unwrap();
        for phase in [
            "snapshot.git-enumeration",
            "snapshot.hash",
            "snapshot.git-status",
            "freshness.artifacts",
        ] {
            assert!(trace.contains(&format!("phase {phase} ")), "{trace}");
        }
        assert!(trace.lines().all(|line| line.len() <= 1024));
        assert_eq!(before, report_records(&fixture));
    }
    fixture.write(".chough/cases/cli.cases.toml", "broken case file");
    let loader_error = traced_report(&fixture, &["cases", "list"], false);
    for command in ["status", "next"] {
        let before = report_records(&fixture);
        let quiet = traced_report(&fixture, &[command], false);
        let traced = traced_report(&fixture, &[command], true);
        assert!(!quiet.status.success());
        assert_eq!(
            quiet.stderr, loader_error.stderr,
            "preserve the original loader error chain"
        );
        assert_eq!(quiet.status.code(), traced.status.code());
        assert_eq!(quiet.stdout, traced.stdout);
        let traced_error = String::from_utf8(traced.stderr)
            .unwrap()
            .split_inclusive('\n')
            .filter(|line| !line.starts_with("chough-trace: "))
            .collect::<String>();
        assert_eq!(traced_error, String::from_utf8(quiet.stderr).unwrap());
        assert_eq!(before, report_records(&fixture));
    }
}

#[test]
fn report_read_context_preserves_missing_retired_and_duplicate_case_outcomes() {
    let fixture = read_budget_fixture(true);
    let path = ".chough/cases/cli.cases.toml";
    let original = fixture.read(path);
    fixture.write(
        path,
        &original.replace("status = \"active\"", "status = \"retired\""),
    );
    assert_eq!(report_freshness(&fixture, "local"), "stale-case-definition");
    std::fs::remove_file(fixture.root().join(path)).unwrap();
    assert_eq!(report_freshness(&fixture, "local"), "stale-case-definition");
    fixture.write(path, &original.replace("TC-cli-report-slug", "TC-cli-0001"));
    let before = report_records(&fixture);
    for command in ["next", "status"] {
        let output = traced_report(&fixture, &[command], true);
        assert!(!output.status.success());
        assert!(
            String::from_utf8(output.stderr)
                .unwrap()
                .contains("duplicate case ID TC-cli-0001")
        );
        assert_eq!(before, report_records(&fixture));
    }
    fixture.write(path, &original);
    assert_eq!(report_freshness(&fixture, "local"), "current-observation");
}

/// Open questions are part of resuming (LIFE-3): `next` shows them bounded like
/// blockers, `status` reports every one, and resolving one removes it (#84).
#[cfg(unix)]
#[test]
fn open_questions_appear_in_next_and_status() {
    let fixture = approved_at_plan("question-change");
    let questions: Vec<String> = (1..=12)
        .map(|n| format!("Should SAVE{n} stack with SAVE10?"))
        .collect();
    let mut args = vec!["checkpoint"];
    for question in &questions {
        args.extend(["--question", question.as_str()]);
    }
    fixture.ok(&args);

    let next = fixture.ok(&["next", "--json"]);
    assert_eq!(next["open_questions"]["total"], 12, "{next:#}");
    let items = next["open_questions"]["items"].as_array().unwrap();
    assert_eq!(items.len(), 10, "{next:#}");
    assert_eq!(items[0], questions[0].as_str());
    let shown = text(&fixture, &["next"]);
    assert!(shown.contains("Open questions: 12 open"), "{shown}");
    assert!(shown.contains(&format!("  - {}", questions[0])), "{shown}");
    assert!(shown.contains("2 more; chough status"), "{shown}");
    let status = fixture.ok(&["status"]);
    assert_eq!(
        status["checkpoint"]["open_questions"],
        Value::from(questions.clone()),
        "{status:#}"
    );

    fixture.ok(&["checkpoint", "--resolve-question", &questions[0]]);
    let next = fixture.ok(&["next", "--json"]);
    assert_eq!(next["open_questions"]["total"], 11);
    assert_ne!(next["open_questions"]["items"][0], questions[0].as_str());
    let status = fixture.ok(&["status"]);
    assert!(
        !status["checkpoint"]["open_questions"]
            .as_array()
            .unwrap()
            .contains(&Value::from(questions[0].as_str()))
    );
}

/// DRIVE-14 (REQ-cli-032): a checkpoint at exactly the 1 MiB cap is read, and `next`,
/// `status` and `context` answer within the debug-build budget of 2 seconds, with the
/// focused view still within 16,384 bytes; one byte more is refused naming the cap.
#[test]
fn a_checkpoint_at_the_cap_stays_fast_and_one_byte_more_is_refused() {
    let fixture = Fixture::new();
    fixture.init();
    let mut session = fixture.session();
    let lists = [
        "decisions",
        "completed",
        "open_questions",
        "blockers",
        "awaiting_human",
    ];
    for list in lists {
        session[list] = json!([]);
    }
    let file = fixture.session_file();
    let existing = fixture.read(&file);
    let size = |session: &Value| render_session(&existing, session).len();
    'fill: for list in lists {
        for index in 0..199 {
            if size(&session) + 4_200 > common::CHECKPOINT_CAP {
                break 'fill;
            }
            session[list]
                .as_array_mut()
                .unwrap()
                .push(json!(format!("{list} {index:03} {}", "x".repeat(4_000))));
        }
    }
    let compact = render_session(&existing, &session);
    let at_cap = format!(
        "{compact}{}",
        " ".repeat(common::CHECKPOINT_CAP - compact.len())
    );
    assert_eq!(at_cap.len(), common::CHECKPOINT_CAP);
    fixture.write(&file, &at_cap);
    for args in [
        &["next"][..],
        &["next", "--json"],
        &["status", "--json"],
        &["context"],
    ] {
        let started = std::time::Instant::now();
        let output = fixture.run(args);
        let elapsed = started.elapsed();
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(
            elapsed.as_secs_f64() < 2.0,
            "{args:?} took {elapsed:?} at the cap"
        );
        if args[0] == "next" {
            assert!(
                output.stdout.len() <= 16_384,
                "{args:?}: {}",
                output.stdout.len()
            );
        }
    }
    fixture.write(&file, &format!("{at_cap} "));
    let output = fixture.run(&["next"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("1048576"));
}

/// F1 of the third fresh-eyes round (REQ-cli-021): at accept, with the change verifying
/// and the review gate open, SpecSync's own next action names its review for a
/// reviewer; no field of `next` or `status`, text or JSON, passes that command on, so
/// no agent is routed to review its own work.
#[cfg(unix)]
#[test]
fn next_at_accept_never_passes_on_specsyncs_review_command() {
    let fixture = approved_at_plan("review-change");
    while fixture.checkpoint()["stage"]["current"] != "accept" {
        fixture.ok(&["stage", "advance", "--json"]);
    }
    fixture.write(".stub-state", "verifying\n");
    fixture.write(
        ".stub-next",
        "run `specsync change review review-change --reviewer <human>` after the PR's scoped review passes\n",
    );
    fixture.ok(&[
        "checkpoint",
        "--awaiting-human",
        "Implementation review of review-change",
    ]);
    let mut found = vec![];
    strings(&fixture.ok(&["next", "--json"]), &mut found);
    // `native_specsync` carries SpecSync's own report verbatim (REQ-cli-003), beside
    // `native_next_action_authority`, which says a review it names is the human's
    // decision; every field Chough derives from it is checked.
    let mut status = fixture.ok(&["status", "--json"]);
    status["native_specsync"] = Value::Null;
    strings(&status, &mut found);
    let output = fixture.run(&["next", "--environment", "local"]);
    assert!(output.status.success(), "next failed");
    found.push(String::from_utf8_lossy(&output.stdout).into_owned());
    let passed_on: Vec<&String> = found
        .iter()
        .filter(|text| text.contains("specsync change review"))
        .collect();
    assert!(
        passed_on.is_empty(),
        "SpecSync's review command is passed on at accept: {passed_on:?}"
    );
}

/// #76 (REQ-cli-021): `chough next` guides a fresh agent through the stages: right after
/// init it names `hi check` and then `chough context`; at test, `chough cases select`,
/// `chough cases run` and `chough bug add`; at accept while the change is verifying, the
/// human's review through `--close-gate` with `--verdict` or opening the review gate,
/// and never `specsync change review` with an agent as reviewer.
#[cfg(unix)]
#[test]
fn next_guides_a_fresh_agent_from_init_to_accept() {
    let fixture = Fixture::new();
    fixture.init();
    let action = &fixture.ok(&["next", "--json"])["next_valid_action"];
    let text = action["action"].as_str().unwrap();
    let check = text.find("`hi check`").expect(text);
    let context = text.find("`chough context`").expect(text);
    assert!(check < context, "{text}");
    assert_eq!(action["command"], "hi check");

    // At test, with no native lifecycle gating the move.
    while fixture.checkpoint()["stage"]["current"] != "test" {
        fixture.ok(&["stage", "advance", "--json"]);
    }
    let action = &fixture.ok(&["next", "--json"])["next_valid_action"];
    let text = action["action"].as_str().unwrap();
    for part in [
        "`chough cases select --requirement <id>`",
        "`chough cases run <case-id> --environment <env>`",
        "`chough bug add`",
    ] {
        assert!(text.contains(part), "missing {part}: {text}");
    }
    assert_eq!(
        action["command"],
        "chough cases run <case-id> --environment <env>"
    );

    // At accept while the native change is verifying.
    let fixture = approved_at_plan("verify-change");
    while fixture.checkpoint()["stage"]["current"] != "accept" {
        fixture.ok(&["stage", "advance", "--json"]);
    }
    fixture.write(".stub-state", "verifying\n");
    let next = fixture.ok(&["next", "--json"]);
    let action = &next["next_valid_action"];
    let text = action["action"].as_str().unwrap();
    assert!(text.starts_with("The human reviews next."), "{text}");
    for part in [
        "chough change ship verify-change --close-gate",
        "--verdict block",
        "--awaiting-human \"Implementation review of verify-change\" --holds accept --drives review",
    ] {
        assert!(text.contains(part), "missing {part}: {text}");
    }
    let mut found = vec![];
    strings(&next, &mut found);
    let status = fixture.ok(&["status", "--json"]);
    strings(&status, &mut found);
    assert!(
        found
            .iter()
            .all(|text| !text.contains("specsync change review")),
        "an agent-run review is named at accept"
    );
    // With the review gate open, the gate waits and names the verdict.
    fixture.ok(&[
        "checkpoint",
        "--awaiting-human",
        "Implementation review of verify-change",
    ]);
    let action = &fixture.ok(&["next", "--json"])["next_valid_action"];
    let text = action["action"].as_str().unwrap();
    assert!(
        text.starts_with("Waiting for a human decision: Implementation review of verify-change.")
            && text.contains("chough change ship verify-change")
            && text.contains("--verdict block"),
        "{text}"
    );
}

/// #384 (s1-F12 part b): at test, `chough next` names the standing required lane as a
/// command `fledge lanes run` can run; with no required lane set, the advice names no
/// lane.
#[cfg(unix)]
#[test]
fn next_at_test_names_the_required_lane() {
    let fixture = Fixture::new();
    fixture.init();
    while fixture.checkpoint()["stage"]["current"] != "test" {
        fixture.ok(&["stage", "advance", "--json"]);
    }
    let action = &fixture.ok(&["next", "--json"])["next_valid_action"];
    let text = action["action"].as_str().unwrap();
    assert!(
        !text.contains("required lane"),
        "no lane is set, so the advice names none: {text}"
    );
    // No native change is recorded, so the advice names the work, not a change
    // (live dogfood, 2026-12-17).
    assert!(
        text.contains("Select the cases this work affects"),
        "{text}"
    );
    assert!(!text.contains("this change affects"), "{text}");
    fixture.write(
        "fledge.toml",
        "[tasks]\ntest = \"cargo test\"\n\n[lanes.verify]\ntasks = [\"test\"]\n",
    );
    fixture.ok(&[
        "pref",
        "set",
        "required-lane",
        "verify",
        "--source",
        "Human: run the verify lane",
    ]);
    let action = &fixture.ok(&["next", "--json"])["next_valid_action"];
    let text = action["action"].as_str().unwrap();
    assert!(
        text.contains("The project's required lane is `verify`: `fledge lanes run verify`."),
        "{text}"
    );
}

/// REQ-cli-021, REQ-records-014, TC-cli-accept-ships-through-change-ship (N1): at accept
/// while verifying, the human's decision to ship goes through `chough change ship <id>
/// --close-gate`, which closes the gate only after the native ship; in a project whose
/// records SpecSync's verification counts, the action also says to commit the review
/// gate and run `chough change check <id>` again before the ship, so nothing under
/// `.chough/` changes between the check and the finalize.
#[test]
fn at_accept_the_decision_ships_through_change_ship_and_commit_first_commits_the_gate() {
    let fixture = approved_at_plan("ship-change");
    while fixture.checkpoint()["stage"]["current"] != "accept" {
        fixture.ok(&["stage", "advance", "--json"]);
    }
    fixture.write(".stub-state", "verifying\n");
    let action = |fixture: &Fixture| -> String {
        fixture.ok(&["next", "--json"])["next_valid_action"]["action"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let commit_step =
        "commit the gate and run `chough change check ship-change` again before the ship";
    fixture.write(".specsync/sdd.json", "{\"enabled\": true}\n");
    let commit_first = action(&fixture);
    for part in [
        "chough change ship ship-change --close-gate",
        "--verdict block",
        commit_step,
    ] {
        assert!(
            commit_first.contains(part),
            "missing {part}: {commit_first}"
        );
    }
    fixture.write(
        ".specsync/sdd.json",
        "{\"enabled\": true, \"verification_ignored_paths\": [\".chough/sessions/\", \".chough/archive/\", \".chough/bugs/\"]}\n",
    );
    let any_point = action(&fixture);
    assert!(
        any_point.contains("chough change ship ship-change --close-gate")
            && !any_point.contains(commit_step),
        "{any_point}"
    );
}

/// BUG-0023 (REQ-cli-021): with 500 referenced observations (linked by 40 bugs, as the
/// bounds test links them) and those 40 bugs, the first 40
/// lines of `chough status` give the stage, the next action and its command, the open
/// gates and the blockers, and its JSON starts with a `summary` holding the same next
/// action as `chough next --json`.
#[test]
fn status_leads_with_the_same_summary_as_next() {
    let fixture = Fixture::new();
    fixture.init();
    let ids: Vec<String> = (0..500).map(|index| format!("OBS-{index:04}")).collect();
    let mut args = vec!["checkpoint".to_string()];
    for gate in ["First gate", "Second gate"] {
        args.extend(["--awaiting-human".into(), gate.into()]);
    }
    args.extend(["--blocker".into(), "The staging database is down".into()]);
    fixture.ok(&args.iter().map(String::as_str).collect::<Vec<_>>());
    for (index, linked) in ids.chunks(13).enumerate().take(40) {
        let linked: Vec<&str> = linked.iter().map(String::as_str).collect();
        fixture.bug_md(
            &format!("2026-11-10-fixture-{index:02}"),
            "in-scope",
            "open",
            &linked,
        );
    }
    let output = text(&fixture, &["status"]);
    assert!(
        output.starts_with("{\n  \"summary\": {"),
        "{}",
        &output[..200]
    );
    let head: String = output.lines().take(40).collect::<Vec<_>>().join("\n");
    for part in [
        "\"stage\"",
        "\"current\": \"intent\"",
        "\"next_valid_action\"",
        "\"command\"",
        "First gate",
        "Second gate",
        "The staging database is down",
    ] {
        assert!(
            head.contains(part),
            "missing {part} in the first 40 lines:\n{head}"
        );
    }
    let status: Value = serde_json::from_str(&output).unwrap();
    let next = fixture.ok(&["next", "--json"]);
    assert_eq!(
        status["summary"]["next_valid_action"],
        next["next_valid_action"]
    );
}

/// Fresh-eyes finding 12 (t38j, 2026-11-12): `chough status` is the full report, so its
/// summary gives the next valid action whole, never cut mid-command as
/// "`chough stage  [cut]"; `chough next`, the bounded view, keeps its per-string bound and
/// marks the cut, cutting the text around a command and never the command (F5).
#[test]
fn status_gives_the_next_valid_action_whole() {
    let fixture = Fixture::new();
    fixture.init();
    let next_action = format!(
        "{}Then run `chough stage advance` to move on.",
        "Check each SYNTHETIC part of the plan against the scope before moving on. ".repeat(9)
    );
    assert!(next_action.len() > 600);
    fixture.ok(&["stage", "advance", "--json"]);
    fixture.ok(&[
        "stage",
        "skip",
        "--json",
        "--reason",
        "SYNTHETIC: no visuals",
    ]);
    fixture.ok(&["stage", "advance", "--json"]);
    // A stage move replaces the next action (#388), so it is written at build.
    fixture.ok(&["checkpoint", "--next-action", &next_action]);
    let whole = format!(
        "Continue build: {next_action} Implement within the approved plan, then advance to `test` (`chough stage advance`) and record test evidence there."
    );

    let status: Value = serde_json::from_str(&text(&fixture, &["status"])).unwrap();
    assert_eq!(status["summary"]["stage"]["current"], "build", "{status:#}");
    assert_eq!(
        status["summary"]["next_valid_action"]["action"], whole,
        "{:#}",
        status["summary"]
    );
    assert_eq!(status["next_valid_action"], whole);

    let next = fixture.ok(&["next", "--json"]);
    let shown = next["next_valid_action"]["action"].as_str().unwrap();
    // The cut keeps every code span of the text it drops, in order: the agent's
    // command, then the stage and command of the build guidance (#388).
    let command = " `chough stage advance` `test` `chough stage advance`";
    assert!(
        shown.ends_with(&format!(" [cut]{command}")) && shown.len() <= 512 + command.len(),
        "{shown}"
    );
}

/// CLI-1 (REQ-cli-076): at intent, design and build a change-carrying
/// session with no open gate names the command that moves the lifecycle forward and the
/// human decision that belongs to a person, so a newcomer never strands at
/// `Continue <stage>` with no Run: line. A session carrying no native change keeps the
/// generic action (status_gives_the_next_valid_action_whole pins build without one).
#[cfg(unix)]
fn change_carrying_at(stage: &str) -> Fixture {
    let fixture = Fixture::new();
    fixture.stubs();
    fixture.native("approved");
    fixture.init();
    fixture.ok(&[
        "checkpoint",
        "--native-change",
        "view-change",
        "--criterion",
        "LIFE-1",
    ]);
    fixture.no_spec_approval("view-change");
    match stage {
        "intent" => {}
        "design" => {
            fixture.ok(&["stage", "advance", "--json"]);
        }
        "build" => {
            fixture.ok(&["stage", "advance", "--json"]);
            fixture.ok(&["stage", "skip", "--json", "--reason", "No visuals"]);
            fixture.ok(&["stage", "advance", "--json"]);
        }
        other => panic!("unexpected stage {other}"),
    }
    fixture
}

#[cfg(unix)]
#[test]
fn a_change_carrying_session_gets_a_stage_aware_run_line_at_intent_design_and_build() {
    for (stage, hint, why, command) in [
        (
            "intent",
            "ask the human to approve it (`chough checkpoint --awaiting-human \"Approve intent\" --holds intent`)",
            "Human intent must be confirmed before planning",
            "chough stage advance --to plan",
        ),
        (
            "design",
            "ask the human to approve them (`chough checkpoint --awaiting-human \"Approve design\" --holds design`)",
            "Design changes need human approval",
            "chough stage advance",
        ),
        (
            "build",
            "Implement within approved scope, record self-driven steps under your own actor",
            "Build ends at `test`, not at `check` or `ship`",
            "chough stage advance",
        ),
    ] {
        let fixture = change_carrying_at(stage);
        let next = fixture.ok(&["next", "--json"]);
        let action = next["next_valid_action"]["action"].as_str().unwrap();
        assert!(
            action.starts_with(&format!("Continue {stage}:")),
            "{stage}: {action}"
        );
        assert!(action.contains(hint), "{stage}: {action}");
        let reason = next["next_valid_action"]["reason"].as_str().unwrap();
        assert!(reason.contains(why), "{stage}: {reason}");
        assert_eq!(
            next["next_valid_action"]["command"].as_str().unwrap(),
            command,
            "{stage}"
        );
        let shown = text(&fixture, &["next"]);
        assert!(shown.contains(&format!("  Run: {command}\n")), "{shown}");
    }
}

/// t37f's seed capture: after a migration, or once a session has finished, the latest
/// failure may be a receipt that a bug or an archived story holds; next still names
/// it, with the bug that links it (REQ-cli-021).
#[test]
fn next_names_the_latest_failure_held_only_as_a_receipt() {
    let fixture = Fixture::new();
    fixture.init();
    fixture.bug_md(
        "2026-01-01-broken",
        "in-scope",
        "verified",
        &["2026-01-01-failing"],
    );
    let path = ".chough/bugs/2026-01-01-broken.md";
    let text = fixture.read(path).replacen(
        "receipts: []\n",
        "receipts:\n  - id: 2026-01-01-failing\n    aliases: OBS-failing-000000000000000000000001\n    claim: the probe failed\n    result: failed\n    observed: 2026-01-01T00:00:10Z\n",
        1,
    );
    fixture.write(path, &text);
    let next = fixture.ok(&["next", "--json"]);
    assert_eq!(next["last_failure"]["id"], "2026-01-01-failing", "{next:#}");
    assert_eq!(
        next["last_failure"]["bugs"]["items"][0]["id"], "2026-01-01-broken",
        "{next:#}"
    );
    let shown = text_of(&fixture);
    assert!(
        shown.contains("Last failure: 2026-01-01-failing"),
        "{shown}"
    );
}

fn text_of(fixture: &Fixture) -> String {
    let output = fixture.run(&["next"]);
    String::from_utf8_lossy(&output.stdout).to_string()
}

/// REQ-cli-021, TC-cli-next-at-plan-names-the-scope-gate (t38j's fresh-eyes report): at
/// plan, while the native change waits for approval, `next` and `status` name the human
/// scope gate, opening it and closing it with the human's decision, and pass on none of
/// SpecSync's own `specsync change approve <id> --actor <name>`, so no agent is routed to
/// approve its own scope; once the gate is open, `next` waits for the human.
#[cfg(unix)]
#[test]
fn at_plan_next_names_the_scope_gate_and_never_specsyncs_approve() {
    let fixture = approved_at_plan("scope-change");
    fixture.write(".stub-state", "draft\n");
    let approve = "run `specsync change approve scope-change --actor <name>`";
    fixture.write(".stub-next", &format!("{approve}\n"));
    let next = fixture.ok(&["next", "--json"]);
    let text = next["next_valid_action"]["action"].as_str().unwrap();
    for part in [
        "chough checkpoint --awaiting-human",
        "--drives approve",
        "chough checkpoint --close-gate",
    ] {
        assert!(text.contains(part), "missing {part}: {text}");
    }
    let mut found = vec![];
    strings(&next, &mut found);
    // Status keeps SpecSync's raw output as SpecSync printed it; Chough passes none of it
    // on as an action.
    let mut status = fixture.ok(&["status", "--json"]);
    status["native_specsync"] = Value::Null;
    strings(&status, &mut found);
    let text_view = String::from_utf8_lossy(&fixture.run(&["next"]).stdout).into_owned();
    found.push(text_view);
    for text in &found {
        assert!(
            !text.contains("specsync change approve scope-change --actor"),
            "SpecSync's approve is passed on at plan: {text}"
        );
    }
    fixture.ok(&[
        "checkpoint",
        "--awaiting-human",
        "Approve the scope of scope-change",
        "--drives",
        "approve",
    ]);
    let next = fixture.ok(&["next", "--json"]);
    let text = next["next_valid_action"]["action"].as_str().unwrap();
    assert!(
        text.starts_with("Waiting for a human decision: Approve the scope of scope-change."),
        "{text}"
    );
    let mut found = vec![];
    strings(&next, &mut found);
    assert!(
        found
            .iter()
            .all(|text| !text.contains("specsync change approve scope-change --actor")),
        "SpecSync's approve is passed on while the gate waits"
    );
}

/// Fresh-eyes F12e (second round, 2026-11-12): with no native change recorded, next's
/// native line said "Native change: none recorded (read observed)", a read state of no
/// change. It says only that none is recorded, configured or not; SpecSync's own next
/// step, when it gives one, keeps its line.
#[cfg(unix)]
#[test]
fn next_with_no_native_change_says_only_that_none_is_recorded() {
    let unconfigured = Fixture::new();
    unconfigured.init();
    let configured = Fixture::new();
    configured.stubs();
    configured.native("draft");
    configured.init();
    for (fixture, native_next) in [(&unconfigured, false), (&configured, true)] {
        let shown = text(fixture, &["next"]);
        let native: Vec<&str> = shown
            .lines()
            .filter(|line| line.starts_with("Native change"))
            .collect();
        assert_eq!(native, ["Native change: none recorded"], "{shown}");
        assert!(!shown.contains("(read "), "{shown}");
        assert_eq!(
            shown.contains(
                "  SpecSync's own next step, for reference (the step to take now is Next): stub next action for draft"
            ),
            native_next,
            "{shown}"
        );
    }
}

/// Whether `text` names an internal trace ID: `FLOW-`, `LIFE-`, `DRIVE-`, `KNOW-` or
/// `REQ-` followed by a letter or digit.
fn names_trace_id(text: &str) -> bool {
    ["FLOW-", "LIFE-", "DRIVE-", "KNOW-", "REQ-"]
        .iter()
        .any(|prefix| {
            text.match_indices(prefix).any(|(at, _)| {
                text[at + prefix.len()..]
                    .chars()
                    .next()
                    .is_some_and(|next| next.is_ascii_alphanumeric())
            })
        })
}

/// Fresh-eyes F12f (second round, 2026-11-12): next's Why line named FLOW-23 ("...which
/// only the human gives (FLOW-23)."). The reasons next and status give a human carry no
/// internal trace ID; the IDs stay in code comments and the docs. The scope gate at plan,
/// as reported, and the review at accept are read from next and status; every other
/// reason the next valid action can give is read where it is written.
#[cfg(unix)]
#[test]
fn next_and_status_reasons_name_no_trace_id() {
    let plan = approved_at_plan("trace-scope");
    plan.write(".stub-state", "draft\n");
    plan.write(
        ".stub-next",
        "run `specsync change approve trace-scope --actor <name>`\n",
    );
    let accept = approved_at_plan("trace-review");
    while accept.checkpoint()["stage"]["current"] != "accept" {
        accept.ok(&["stage", "advance", "--json"]);
    }
    accept.write(".stub-state", "verifying\n");
    for fixture in [&plan, &accept] {
        let shown = text(fixture, &["next"]);
        let why = shown
            .lines()
            .find(|line| line.starts_with("  Why: "))
            .unwrap_or_else(|| panic!("no Why line in:\n{shown}"));
        assert!(!names_trace_id(why), "{why}");
        let next = fixture.ok(&["next", "--json"]);
        let reason = next["next_valid_action"]["reason"].as_str().unwrap();
        assert!(!names_trace_id(reason), "{reason}");
        let status = fixture.ok(&["status", "--json"]);
        let reason = status["summary"]["next_valid_action"]["reason"]
            .as_str()
            .unwrap();
        assert!(!names_trace_id(reason), "{reason}");
    }

    // Each `reason:` field and the lines its value continues on, comments aside.
    let mut named = vec![];
    for file in ["src/stage.rs", "src/main.rs"] {
        let source =
            std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(file))
                .unwrap();
        let lines: Vec<&str> = source.lines().collect();
        let indent = |line: &str| line.len() - line.trim_start().len();
        for (index, line) in lines.iter().enumerate() {
            if !line.trim_start().starts_with("reason:") {
                continue;
            }
            let value: Vec<&str> = std::iter::once(*line)
                .chain(
                    lines[index + 1..]
                        .iter()
                        .copied()
                        .take_while(|next| indent(next) > indent(line)),
                )
                .filter(|part| !part.trim_start().starts_with("//"))
                .collect();
            if value.iter().any(|part| names_trace_id(part)) {
                named.push(format!("{file}:{}: {}", index + 1, line.trim()));
            }
        }
    }
    assert!(named.is_empty(), "{named:#?}");
}

/// Fresh-eyes F4 (second round, 2026-11-12; REQ-cli-021): at accept with the native
/// change approved, next's action was "Gate not open (refused:native-approved)" with a
/// bare `specsync change status`. While the change is approved or implementing, it names
/// the review preparation of the accept step in order: `chough change check <id>
/// --no-commit` first when the deltas add or modify requirements, then the affected
/// cases, the review gate, the commit and `chough change check <id>`; status agrees.
#[cfg(unix)]
#[test]
fn at_accept_while_approved_next_names_the_review_preparation_in_order() {
    for (state, adds) in [("approved", false), ("implementing", true)] {
        let id = format!("prep-{state}");
        let fixture = approved_at_plan(&id);
        while fixture.checkpoint()["stage"]["current"] != "accept" {
            fixture.ok(&["stage", "advance", "--json"]);
        }
        fixture.write(".stub-state", &format!("{state}\n"));
        if adds {
            fixture.write(
                &format!(".specsync/changes/{id}/deltas/cli.md"),
                "## ADDED\n\n### REQUIREMENT REQ-cli-900\n\nThe helper SHALL do it.\n",
            );
        }
        let next = fixture.ok(&["next", "--json"]);
        let action = next["next_valid_action"]["action"].as_str().unwrap();
        for refused in ["Gate not open", "refused:", "specsync change status"] {
            assert!(!action.contains(refused), "{state}: {action}");
        }
        let command = next["next_valid_action"]["command"].as_str().unwrap();
        assert!(!command.starts_with("specsync"), "{state}: {command}");
        let materialize = format!("`chough change check {id} --no-commit`");
        let mut steps = vec![
            "`chough cases run <case-id> --environment <env>`".to_string(),
            format!(
                "`chough checkpoint --awaiting-human \"Implementation review of {id}\" --holds accept --drives review`"
            ),
            "commit the source".to_string(),
            format!("`chough change check {id}`"),
        ];
        if adds {
            steps.insert(0, materialize);
            assert_eq!(command, format!("chough change check {id} --no-commit"));
        } else {
            assert!(!action.contains("--no-commit"), "{action}");
            assert_eq!(command, "chough cases run <case-id> --environment <env>");
        }
        let mut from = 0;
        for step in &steps {
            let at = action[from..]
                .find(step.as_str())
                .unwrap_or_else(|| panic!("{state}: {step} missing or out of order in {action}"));
            from += at + step.len();
        }
        let status = fixture.ok(&["status", "--json"]);
        assert_eq!(
            status["summary"]["next_valid_action"]["action"], action,
            "{state}"
        );
    }
}

/// Whether every line of `text` has its backticks in pairs, so no command in it is cut
/// open.
fn commands_closed(text: &str) -> bool {
    text.lines().all(|line| line.matches('`').count() % 2 == 0)
}

/// Fresh-eyes F5 (second round, 2026-11-12; REQ-cli-021): with a long change ID, next
/// cut the ship command to keep its 512-byte string bound. A command that next or status
/// shows, in the next valid action, a gate or a refusal, appears whole whatever its
/// length; the bound cuts the other text. A 120-character ID, at plan while the scope
/// waits for approval and at accept while verifying, in text and JSON.
#[cfg(unix)]
#[test]
fn next_and_status_show_every_command_whole_for_a_long_change_id() {
    let id = format!("long-{}", "x".repeat(115));
    assert_eq!(id.len(), 120);
    let plan = approved_at_plan(&id);
    plan.write(".stub-state", "draft\n");
    plan.write(
        ".stub-next",
        &format!("run `specsync change approve {id} --actor <name>`\n"),
    );
    let accept = approved_at_plan(&id);
    while accept.checkpoint()["stage"]["current"] != "accept" {
        accept.ok(&["stage", "advance", "--json"]);
    }
    accept.write(".stub-state", "verifying\n");
    let scope = format!(
        "chough checkpoint --awaiting-human \"Approve the scope of {id}\" --drives approve"
    );
    let review = format!(
        "chough checkpoint --awaiting-human \"Implementation review of {id}\" --holds accept --drives review"
    );
    let close = "chough checkpoint --close-gate \"<gate>\" --decided-by \"<who>\" --words \"<their words>\" --where \"<where>\" --recorded-by \"<agent>\"";
    let ship = format!("chough change ship {id} --close-gate \"<gate>\"");
    for (fixture, command, shown) in [
        (&plan, &scope, vec![scope.as_str(), close]),
        (&accept, &review, vec![review.as_str(), ship.as_str()]),
    ] {
        let next = fixture.ok(&["next", "--json"]);
        let action = &next["next_valid_action"];
        assert_eq!(action["command"], command.as_str(), "{action:#}");
        let status = fixture.ok(&["status", "--json"]);
        let text_view = text(fixture, &["next"]);
        for whole in &shown {
            let quoted = format!("`{whole}`");
            for (form, text) in [
                ("next --json", action["action"].as_str().unwrap()),
                (
                    "status --json",
                    status["summary"]["next_valid_action"]["action"]
                        .as_str()
                        .unwrap(),
                ),
                ("next", text_view.as_str()),
            ] {
                assert!(text.contains(&quoted), "{form} cuts {quoted}:\n{text}");
            }
        }
        assert!(
            text_view.contains(&format!("  Run: {command}\n")),
            "{text_view}"
        );
        for text in [
            action["action"].as_str().unwrap(),
            action["reason"].as_str().unwrap(),
            next["gate"]["label"].as_str().unwrap_or_default(),
            next["gate"]["detail"].as_str().unwrap_or_default(),
            text_view.as_str(),
        ] {
            assert!(commands_closed(text), "a command is cut open:\n{text}");
        }
    }
}

/// Fresh-eyes round 3, F8 (2026-11-12; REQ-cli-021): at plan after the scope approval,
/// next printed SpecSync's "Native next action: run `specsync change check <id>
/// --commit`" beside Chough's own Next, two next actions that disagree. The text view
/// shows SpecSync's step as its own, for reference, so Next alone is the step to take
/// now; the JSON keeps the native read fields.
#[cfg(unix)]
#[test]
fn at_plan_after_approval_next_shows_specsyncs_step_for_reference_only() {
    let fixture = approved_at_plan("after-approval");
    let native = "run `specsync change check after-approval --commit`";
    fixture.write(".stub-next", &format!("{native}\n"));
    let shown = text(&fixture, &["next"]);
    let line = shown
        .lines()
        .find(|line| line.contains(native))
        .unwrap_or_else(|| panic!("SpecSync's step is not shown:\n{shown}"));
    assert_eq!(
        line,
        format!(
            "  SpecSync's own next step, for reference (the step to take now is Next): {native}"
        )
    );
    assert!(!shown.contains("Native next action"), "{shown}");
    let next = shown
        .lines()
        .find(|line| line.starts_with("Next: "))
        .unwrap();
    assert!(!next.contains("specsync"), "{next}");
    let view = fixture.ok(&["next", "--json"]);
    assert_eq!(view["native"]["next_action"], native, "{view:#}");
    assert_eq!(view["native"]["state"], "approved", "{view:#}");
}

/// A manual case for the F7 test, linking a requirement the fixture does not need to hold.
const F7_CASE: &str = r#"profile = "chough-testing/1"
module = "cli"

[[case]]
id = "TC-cli-f7-run"
title = "The F7 case"
status = "active"
track = "functional"
method = "manual"
criteria = ["LIFE-1"]
requirements = ["REQ-cli-001"]
environments = ["local"]
artifacts = ["reviewer-note"]
setup = ["Fixture"]
steps = ["Look"]
expected = ["it passes"]
"#;

/// Fresh-eyes round 3, F7 (2026-11-12; REQ-cli-021): at test after every case passed,
/// next ran the checkpoint's next action into its own guidance with no separator, still
/// said recorded test evidence was needed, and listed only superseded runs as needing
/// attention, one of them twice (a bare ID and session-qualified through a bug). Once
/// every referenced case's latest run passed and no blocking bug is open, next names
/// `chough stage advance`, the checkpoint's own next action a sentence of its own; a
/// superseded run is counted apart and never listed, and no observation is listed twice.
#[test]
fn at_test_after_every_case_passed_next_names_stage_advance_and_no_superseded_run() {
    let fixture = Fixture::new();
    fixture.hi_stand_in();
    fixture.init();
    fixture.write(".chough/cases/cli.f7.cases.toml", F7_CASE);
    fixture.commit("the F7 fixture");
    // G2 (REQ-cli-031): without SpecSync, --to across an ungated plan needs a reason.
    fixture.ok(&[
        "stage",
        "advance",
        "--to",
        "test",
        "--reason",
        "SYNTHETIC fixture with no human gate",
        "--json",
    ]);
    fixture.ok(&[
        "checkpoint",
        "--case",
        "TC-cli-f7-run",
        "--next-action",
        "Run the selected cases at test",
    ]);
    // The case's earlier run failed, at a revision long gone; a bug links it,
    // session-qualified, and the checkpoint links it bare.
    let failed = "2026-11-10-f7-failed";
    let mut entry = observation(failed, "failed", 1_000);
    entry["cases"] = json!([{"id": "TC-cli-f7-run", "digest": "0".repeat(64)}]);
    write_entry(&fixture, &entry);
    fixture.ok(&["checkpoint", "--observation", failed]);
    fixture.ok(&[
        "bug",
        "add",
        "--title",
        "SYNTHETIC the F7 case failed once",
        "--symptom",
        "SYNTHETIC wrong count",
        "--trigger",
        "SYNTHETIC running the case",
        "--expected",
        "SYNTHETIC three",
        "--actual",
        "SYNTHETIC two",
        "--environment",
        "local",
        "--observation",
        failed,
    ]);
    // Its later run passed.
    fixture.ok(&[
        "evidence",
        "add",
        "--criterion",
        "LIFE-1",
        "--kind",
        "product-test",
        "--outcome",
        "passed",
        "--environment",
        "local",
        "--summary",
        "SYNTHETIC the F7 case passed",
        "--case",
        "TC-cli-f7-run",
    ]);

    let next = fixture.ok(&["next", "--json"]);
    let action = &next["next_valid_action"];
    assert_eq!(action["command"], "chough stage advance", "{action:#}");
    let said = action["action"].as_str().unwrap();
    assert!(said.contains("`chough stage advance`"), "{said}");
    assert!(
        said.contains("Run the selected cases at test. "),
        "the checkpoint's next action runs on: {said}"
    );
    assert!(!said.contains("chough cases select"), "{said}");
    let reason = action["reason"].as_str().unwrap();
    assert!(
        !reason.contains("Recorded test evidence is needed"),
        "{reason}"
    );

    let observations = &next["observations"];
    let listed: Vec<String> = observations["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["id"].as_str().unwrap().to_string())
        .collect();
    assert!(
        listed.iter().all(|id| !id.ends_with(failed)),
        "a superseded run is listed: {observations:#}"
    );
    let mut unique = listed.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), listed.len(), "{observations:#}");
    assert_eq!(observations["superseded"], 1, "{observations:#}");

    let shown = text(&fixture, &["next"]);
    let section: Vec<&str> = shown
        .lines()
        .skip_while(|line| !line.starts_with("Observations needing attention"))
        .take_while(|line| line.starts_with("Observations") || line.starts_with("  "))
        .collect();
    assert!(!section.is_empty(), "{shown}");
    assert!(section.iter().all(|line| !line.contains(failed)), "{shown}");
    assert!(
        section.iter().any(|line| line.contains(" 1 superseded, ")),
        "{shown}"
    );
}

/// A command case that prints ok, for a rerun at accept.
const F4_CASE: &str = r#"profile = "chough-testing/1"
module = "cli"

[[case]]
id = "TC-cli-f4-rerun"
title = "The F4 case"
status = "active"
track = "functional"
method = "automated"
criteria = ["LIFE-1"]
requirements = ["REQ-cli-001"]
paths = ["src/"]
environments = ["local"]
artifacts = ["test-log"]
expected = ["it prints ok"]

[case.bind]
adapter = "command"
argv = ["sh", "-c", "echo ok"]
expect_output = ["ok"]
"#;

/// F4's rerun list, continued (REQ-cli-021): a referenced case that was retired after its
/// run cannot be run again (`chough cases run` refuses it), so next names no rerun of it
/// and goes on to the review gate.
#[cfg(unix)]
#[test]
fn at_accept_next_names_no_rerun_of_a_retired_case() {
    let case = "TC-cli-f4-rerun";
    let id = "f4-retired";
    let fixture = approved_at_plan(id);
    for counter in [".stub-count", ".stub-calls"] {
        let _ = std::fs::remove_file(fixture.root().join(counter));
    }
    fixture.write(
        ".chough/cases/cli.f4.cases.toml",
        &F4_CASE.replace("status = \"active\"", "status = \"retired\""),
    );
    fixture.commit("the F4 case, retired");
    while fixture.checkpoint()["stage"]["current"] != "accept" {
        fixture.ok(&["stage", "advance", "--json"]);
    }
    let stale = "2026-11-12-f4-retired-stale";
    let mut entry = observation(stale, "passed", 1_000);
    entry["cases"] = json!([{"id": case, "digest": "0".repeat(64)}]);
    write_entry(&fixture, &entry);
    fixture.ok(&["checkpoint", "--case", case, "--observation", stale]);
    let next = fixture.ok(&["next", "--json"]);
    let action = next["next_valid_action"]["action"].as_str().unwrap();
    assert!(
        !action.contains(&format!("chough cases run {case}")),
        "a retired case is named for a rerun: {action}"
    );
}

/// Fresh-eyes round 4, F4 (2026-11-12; REQ-cli-021): right after the accept step's first
/// check materialized the requirement text, next routed straight to opening the review
/// gate while it listed the referenced runs as not current. At accept, while the latest
/// run of a case the checkpoint references is not current, next names rerunning that
/// case with `chough cases run` before it names opening the review gate, with the change
/// approved and once the check left it verifying; once the rerun passes, it names the
/// review gate.
#[cfg(unix)]
#[test]
fn at_accept_next_names_rerunning_a_case_that_is_not_current_before_the_review_gate() {
    let case = "TC-cli-f4-rerun";
    let rerun = format!("chough cases run {case} --environment local");
    for state in ["approved", "verifying"] {
        let id = format!("f4-{state}");
        let fixture = approved_at_plan(&id);
        // The stub stops counting its calls, so no native read changes the working tree
        // a run's content identity binds.
        for counter in [".stub-count", ".stub-calls"] {
            let _ = std::fs::remove_file(fixture.root().join(counter));
        }
        fixture.write(".chough/cases/cli.f4.cases.toml", F4_CASE);
        fixture.commit("the F4 case");
        while fixture.checkpoint()["stage"]["current"] != "accept" {
            fixture.ok(&["stage", "advance", "--json"]);
        }
        fixture.write(".stub-state", &format!("{state}\n"));
        // The case's latest run passed at a revision long gone, so it is not current.
        let stale = format!("2026-11-12-f4-{state}-stale");
        let mut entry = observation(&stale, "passed", 1_000);
        entry["cases"] = json!([{"id": case, "digest": "0".repeat(64)}]);
        write_entry(&fixture, &entry);
        fixture.ok(&["checkpoint", "--case", case, "--observation", &stale]);
        let gate = format!(
            "chough checkpoint --awaiting-human \"Implementation review of {id}\" --holds accept --drives review"
        );

        let next = fixture.ok(&["next", "--json"]);
        let action = next["next_valid_action"]["action"].as_str().unwrap();
        assert_eq!(
            next["next_valid_action"]["command"], rerun,
            "{state}: {action}"
        );
        let named = action
            .find(&format!("`{rerun}`"))
            .unwrap_or_else(|| panic!("{state}: no rerun of {case} in {action}"));
        if let Some(at) = action.find(&format!("`{gate}`")) {
            assert!(
                named < at,
                "{state}: the review gate comes first in {action}"
            );
        }

        // Once its rerun passes, next names the review gate.
        let ran = fixture.ok(&["cases", "run", case, "--environment", "local"]);
        assert_eq!(ran["outcome"], "passed", "{ran:#}");
        let next = fixture.ok(&["next", "--json"]);
        let action = next["next_valid_action"]["action"].as_str().unwrap();
        assert_eq!(
            next["next_valid_action"]["command"], gate,
            "{state}: {action}"
        );
        assert!(!action.contains(&rerun), "{state}: {action}");
    }
}

/// 0.6.1 (t38n's fourth fresh-eyes round, F10; REQ-cli-021): with no open session, as
/// after the move into done or `chough session close`, `chough next` printed "Error: no
/// open session" and exited 1. It says there is no open session and names `chough
/// session new <key>`, in text and JSON, and exits 0; the command it names opens a
/// session that `next` then reads.
#[test]
fn next_with_no_open_session_says_so_and_exits_0() {
    let fixture = Fixture::new();
    fixture.init();
    let id = fixture.active_id();
    fixture.ok(&["session", "close", &id, "--reason", "SYNTHETIC set aside"]);
    let shown = fixture.run(&["next"]);
    let text = String::from_utf8_lossy(&shown.stdout);
    assert!(
        shown.status.success(),
        "{}",
        String::from_utf8_lossy(&shown.stderr)
    );
    assert!(
        shown.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&shown.stderr)
    );
    assert!(text.contains("no open session"), "{text}");
    assert!(text.contains(&format!("Run: {NEXT_SESSION}\n")), "{text}");
    let view = fixture.ok(&["next", "--json"]);
    assert_eq!(view["session"], Value::Null, "{view:#}");
    assert_eq!(
        view["next_valid_action"]["command"], NEXT_SESSION,
        "{view:#}"
    );
    assert!(
        view["next_valid_action"]["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("no open session")),
        "{view:#}"
    );
    run_suggested(&fixture, NEXT_SESSION);
    let view = fixture.ok(&["next", "--json"]);
    assert_eq!(view["objective"], "The next piece of work", "{view:#}");
}

/// Every file under `.chough/`, by path, with the checkpoint lock compared by presence:
/// it names whichever writer last took it (REQ-cli-040), so it is lock state, not a record.
fn chough_bytes(fixture: &Fixture) -> std::collections::BTreeMap<String, Vec<u8>> {
    fn visit(
        root: &std::path::Path,
        directory: &std::path::Path,
        found: &mut std::collections::BTreeMap<String, Vec<u8>>,
    ) {
        for entry in std::fs::read_dir(directory).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                visit(root, &path, found);
                continue;
            }
            let name = path.strip_prefix(root).unwrap().display().to_string();
            let bytes = if name.ends_with("checkpoint.lock") {
                vec![]
            } else {
                std::fs::read(&path).unwrap()
            };
            found.insert(name, bytes);
        }
    }
    let mut found = std::collections::BTreeMap::new();
    visit(fixture.root(), &fixture.root().join(".chough"), &mut found);
    found
}

/// A manual case beside F4's command case, for `chough cases record` at the cap.
const CAP_MANUAL_CASE: &str = r#"
[[case]]
id = "TC-cli-cap-manual"
title = "A case recorded by hand"
status = "active"
track = "functional"
method = "manual"
criteria = ["LIFE-1"]
requirements = ["REQ-cli-001"]
environments = ["local"]
artifacts = ["reviewer-note"]
setup = ["Fixture"]
steps = ["Look"]
expected = ["It is right"]
"#;

/// 0.6.1 (REQ-cli-032; bug 2026-11-13-at-the-400-observation-cap-cases-run-writes-its-
/// evidence-entry): with the session's observations list at its 400-entry bound,
/// `chough cases run` ran the case, wrote its evidence entry, then refused with "too many
/// observation (limit 400)", naming no recovery; the entry stayed unreferenced, and at
/// accept next read it as the case's latest run, which hid a stale run. Every write that
/// adds an observation reference (`cases run`, `cases record`, `evidence add`,
/// `checkpoint --observation`) refuses at the cap before running or writing anything,
/// naming the bound and `chough session shelve <id>`; next takes a case's latest run only
/// from the observations the checkpoint references.
#[cfg(unix)]
#[test]
fn at_the_observation_cap_writes_refuse_before_running_and_next_reads_only_referenced_runs() {
    let case = "TC-cli-f4-rerun";
    let rerun = format!("chough cases run {case} --environment local");
    let fixture = approved_at_plan("cap-400");
    for counter in [".stub-count", ".stub-calls"] {
        let _ = std::fs::remove_file(fixture.root().join(counter));
    }
    // The command case leaves a marker in the project, so a run shows even when nothing
    // is recorded.
    fixture.write(
        ".chough/cases/cli.f4.cases.toml",
        &format!(
            "{}{CAP_MANUAL_CASE}",
            F4_CASE.replace("echo ok", "echo ok; echo ran >> ran.marker")
        ),
    );
    fixture.commit("the F4 case and a manual case");
    while fixture.checkpoint()["stage"]["current"] != "accept" {
        fixture.ok(&["stage", "advance", "--json"]);
    }
    let session = fixture.active_id();
    // The case's referenced run passed at a revision long gone, so it is not current.
    let stale = "2026-11-13-cap-400-stale";
    let mut entry = observation(stale, "passed", 1_000);
    entry["cases"] = json!([{"id": case, "digest": "0".repeat(64)}]);
    write_entry(&fixture, &entry);
    fixture.ok(&["checkpoint", "--case", case, "--observation", stale]);
    let references = |fillers: usize| {
        let mut ids = vec![stale.to_string()];
        ids.extend((1..=fillers).map(|index| format!("2026-11-13-cap-filler-{index:03}")));
        format!("[{}]", ids.join(", "))
    };
    fixture.set_front("observations", &references(399));
    assert_eq!(
        fixture.checkpoint()["observations"]
            .as_array()
            .unwrap()
            .len(),
        400
    );

    let writes: [&[&str]; 4] = [
        &["cases", "run", case, "--environment", "local"],
        &[
            "cases",
            "record",
            "TC-cli-cap-manual",
            "--environment",
            "local",
            "--method",
            "manual",
            "--summary",
            "Looked by hand",
            "--verdict",
            "1=pass",
        ],
        &[
            "evidence",
            "add",
            "--criterion",
            "LIFE-1",
            "--requirement",
            "REQ-cli-001",
            "--contract",
            "specs/cli/cli.spec.md",
            "--kind",
            "structural",
            "--outcome",
            "passed",
            "--environment",
            "local",
            "--summary",
            "Looked at the cap",
        ],
        &["checkpoint", "--observation", "2026-11-13-cap-one-more"],
    ];
    for args in writes {
        let before = chough_bytes(&fixture);
        let output = fixture.run(args);
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{args:?} succeeded at the cap");
        assert!(stderr.contains("limit 400"), "{args:?}: {stderr}");
        assert!(
            stderr.contains(&format!("chough session shelve {session}")),
            "{args:?} names no recovery: {stderr}"
        );
        let after = chough_bytes(&fixture);
        let changed: Vec<&String> = before
            .keys()
            .chain(after.keys())
            .filter(|path| before.get(*path) != after.get(*path))
            .collect();
        assert!(changed.is_empty(), "{args:?} changed {changed:?}: {stderr}");
        assert!(
            !fixture.root().join("ran.marker").exists(),
            "{args:?} ran the case at the cap"
        );
    }

    // One under the cap the run is recorded; its entry, newer and current, is then left
    // unreferenced, as the refused write left it. Next still names rerunning the case,
    // since the run the checkpoint references is not current.
    fixture.set_front("observations", &references(398));
    let ran = fixture.ok(&["cases", "run", case, "--environment", "local"]);
    assert_eq!(ran["outcome"], "passed", "{ran:#}");
    let newer = ran["observation"].as_str().unwrap().to_string();
    assert_eq!(
        fixture.checkpoint()["observations"]
            .as_array()
            .unwrap()
            .len(),
        400
    );
    fixture.set_front("observations", &references(398));
    assert!(evidence_dir(&fixture).join(format!("{newer}.md")).exists());
    let next = fixture.ok(&["next", "--json"]);
    let action = next["next_valid_action"]["action"].as_str().unwrap();
    assert_eq!(
        next["next_valid_action"]["command"], rerun,
        "the unreferenced run {newer} counted as the latest: {action}"
    );
}

/// REQ-cli-021, REQ-history-006 (#371), TC-history-next-names-finishing-the-archive:
/// after the move into done, while the archived session's folder still holds files,
/// `chough next` names committing the session folder, the story and the journal post,
/// then `chough doctor --fix`; after the commit it names `chough doctor --fix`; once the
/// folder is gone it names only `chough session new <key>`. In every state it says there
/// is no open session and names `chough session new <key>` (REQ-history-006).
#[test]
fn next_names_finishing_the_archive_until_the_folder_is_gone() {
    let fixture = Fixture::new();
    fixture.ok(&["session", "new", "alpha", "--objective", "Ship alpha"]);
    let id = fixture.active_id();
    for _ in 0..5 {
        fixture.ok(&["stage", "advance", "--json"]);
    }
    fixture.commit("alpha at accept");
    fixture.ok(&["stage", "advance", "--json"]);
    let folder = format!(".chough/sessions/{id}/");
    let story = format!(".chough/archive/sessions/{id}.md");
    assert!(
        fixture.exists(&folder),
        "the move into done removed the folder"
    );
    let posts: Vec<String> = std::fs::read_dir(fixture.root().join("knowledge/journal"))
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .filter(|name| name.ends_with(".md"))
                .collect()
        })
        .unwrap_or_default();
    assert!(
        !posts.is_empty(),
        "the move into done wrote no journal post"
    );
    let shown = text(&fixture, &["next"]);
    assert!(
        shown.contains(&format!("Finish the archive of session {id}")),
        "{shown}"
    );
    assert!(shown.contains(&folder) && shown.contains(&story), "{shown}");
    for post in &posts {
        assert!(shown.contains(post.as_str()), "{post}: {shown}");
    }
    assert!(
        shown.contains("git commit") && shown.contains("chough doctor --fix"),
        "{shown}"
    );
    assert!(
        shown.contains("no open session") && shown.contains("chough session new <key>"),
        "{shown}"
    );

    fixture.commit("the archive");
    let shown = text(&fixture, &["next"]);
    assert!(
        shown.contains(&format!(
            "Finish the archive of session {id} with chough doctor --fix"
        )),
        "{shown}"
    );
    assert!(shown.contains("Run: chough doctor --fix"), "{shown}");
    assert!(
        shown.contains("no open session") && shown.contains("chough session new <key>"),
        "{shown}"
    );

    let _ = fixture.run(&["doctor", "--fix"]);
    assert!(!fixture.exists(&folder));
    let shown = text(&fixture, &["next"]);
    assert!(
        shown.contains("no open session") && shown.contains("chough session new <key>"),
        "{shown}"
    );
    assert!(!shown.contains("doctor --fix"), "{shown}");
}

/// The `alpha` session moved into done with its files left uncommitted, so its folder
/// stays; returns its ID.
fn archived_and_left(fixture: &Fixture) -> String {
    fixture.ok(&["session", "new", "alpha", "--objective", "Ship alpha"]);
    let id = fixture.active_id();
    for _ in 0..5 {
        fixture.ok(&["stage", "advance", "--json"]);
    }
    fixture.commit("alpha at accept");
    fixture.ok(&["stage", "advance", "--json"]);
    assert!(fixture.exists(&format!(".chough/sessions/{id}")));
    id
}

/// REQ-cli-021 (#371, fable-lead's review of D1), TC-cli-next-names-the-archive-with-a-session-open:
/// with another session open while an archived session's folder still holds files, `next`
/// names finishing the archive on the line right below the objective, and in JSON as
/// `unfinished_archive`; the next valid action stays the open session's. Once the folder
/// is gone the line and the field are gone.
#[test]
fn next_with_a_session_open_names_an_unfinished_archive_first() {
    let fixture = Fixture::new();
    let id = archived_and_left(&fixture);
    fixture.ok(&["session", "new", "beta", "--objective", "Ship beta"]);
    let shown = text(&fixture, &["next"]);
    let lines: Vec<&str> = shown.lines().collect();
    assert_eq!(lines[0], "Objective: Ship beta", "{shown}");
    let archive = lines
        .iter()
        .position(|line| line.starts_with(&format!("Archive: Finish the archive of session {id}")))
        .unwrap_or_else(|| panic!("{shown}"));
    let stage = lines
        .iter()
        .position(|line| line.starts_with("Stage: "))
        .unwrap();
    assert!(archive < stage, "{shown}");
    assert!(lines[archive].contains("Run: git add -- "), "{shown}");
    let view = fixture.ok(&["next", "--json"]);
    assert_eq!(
        view["unfinished_archive"]["session"],
        id.as_str(),
        "{view:#}"
    );
    assert_eq!(view["unfinished_archive"]["others"], 0, "{view:#}");
    let status = fixture.ok(&["status", "--json"]);
    assert_eq!(
        view["next_valid_action"]["command"], status["summary"]["next_valid_action"]["command"],
        "{view:#}\n{status:#}"
    );
    assert!(
        !view["next_valid_action"]["action"]
            .as_str()
            .unwrap_or_default()
            .contains("Finish the archive"),
        "{view:#}"
    );

    fixture.commit("the archive and beta");
    let _ = fixture.run(&["doctor", "--fix"]);
    assert!(!fixture.exists(&format!(".chough/sessions/{id}")));
    let shown = text(&fixture, &["next"]);
    assert!(!shown.contains("Archive: "), "{shown}");
    let view = fixture.ok(&["next", "--json"]);
    assert_eq!(view["unfinished_archive"], Value::Null, "{view:#}");
}

/// REQ-cli-021 (#371, fable-lead's review of D1), TC-cli-the-finish-command-quotes-each-path:
/// `next` reads Git's status with `-z`, so a journal post whose name Git would quote is
/// named, and its Run command quotes each path for the shell and leaves macOS metadata
/// out: run as given, it commits the folder, the story and the post, and not a
/// `.DS_Store` in the folder.
#[cfg(unix)]
#[test]
fn the_finish_command_quotes_each_path_and_leaves_metadata_out() {
    let fixture = Fixture::new();
    let id = archived_and_left(&fixture);
    let journal = fixture.root().join("knowledge/journal");
    let post = std::fs::read_dir(&journal)
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .find(|name| name.ends_with(".md"))
        .unwrap();
    let renamed = format!("knowledge/journal/café {post}");
    std::fs::rename(journal.join(&post), fixture.root().join(&renamed)).unwrap();
    fixture.write(&format!(".chough/sessions/{id}/.DS_Store"), "finder\n");
    let view = fixture.ok(&["next", "--json"]);
    let command = view["next_valid_action"]["command"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(command.contains(&format!("'{renamed}'")), "{command}");
    let commit = command
        .strip_suffix(" && chough doctor --fix")
        .unwrap_or_else(|| panic!("{command}"));
    let output = std::process::Command::new("sh")
        .current_dir(fixture.root())
        .env("GIT_AUTHOR_NAME", "Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
        .env("GIT_COMMITTER_NAME", "Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
        .args(["-c", commit])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{commit}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    let status = std::process::Command::new("git")
        .current_dir(fixture.root())
        .args(["status", "--porcelain", "-z", "--untracked-files=all"])
        .output()
        .unwrap();
    let left = String::from_utf8_lossy(&status.stdout).into_owned();
    let left: Vec<&str> = left.split('\0').filter(|line| !line.is_empty()).collect();
    assert_eq!(
        left,
        vec![format!("?? .chough/sessions/{id}/.DS_Store")],
        "{left:?}"
    );
    let shown = text(&fixture, &["next"]);
    assert!(
        shown.contains(&format!(
            "Finish the archive of session {id} with chough doctor --fix"
        )),
        "{shown}"
    );
}

/// Run `command` exactly as a person pastes what follows `Run:`, in the fixture's root,
/// with this build's `chough` on PATH, the fixture's user configuration and a committer.
#[cfg(unix)]
fn run_printed(fixture: &Fixture, command: &str) -> std::process::Output {
    let mut paths = vec![
        std::path::Path::new(env!("CARGO_BIN_EXE_chough"))
            .parent()
            .unwrap()
            .to_path_buf(),
    ];
    paths.extend(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    ));
    let mut shell = std::process::Command::new("sh");
    shell
        .current_dir(fixture.root())
        .env("PATH", std::env::join_paths(paths).unwrap())
        .env("XDG_CONFIG_HOME", fixture.root().join(common::USER_CONFIG))
        .env("GIT_AUTHOR_NAME", "Test")
        .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
        .env("GIT_COMMITTER_NAME", "Test")
        .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
        .env("GIT_CONFIG_COUNT", "1")
        .env("GIT_CONFIG_KEY_0", "commit.gpgsign")
        .env("GIT_CONFIG_VALUE_0", "false");
    for name in common::ACTOR_VARIABLES {
        shell.env_remove(name);
    }
    shell.args(["-c", command]).output().unwrap()
}

/// The files the last commit holds.
#[cfg(unix)]
fn last_commit(fixture: &Fixture) -> (String, Vec<String>) {
    let output = std::process::Command::new("git")
        .current_dir(fixture.root())
        .args(["log", "-1", "--name-only", "--format=%s"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    let mut lines = text.lines().filter(|line| !line.is_empty());
    let subject = lines.next().unwrap_or_default().to_string();
    (subject, lines.map(str::to_string).collect())
}

/// REQ-cli-021 (#371, tester2's run of D1 on real repositories): with other archived
/// folders waiting and a session open, what follows `Run:` on the Archive line is the
/// command alone, the count of the others before it, and run as printed it commits the
/// first archive's files and story and finishes it.
#[cfg(unix)]
#[test]
fn the_archive_line_runs_as_printed_with_other_archives_waiting() {
    let fixture = Fixture::new();
    let first = archived_and_left(&fixture);
    // A second archive, moved into done with nothing committed, so neither folder's
    // files are committed when the line is read.
    fixture.ok(&["session", "new", "beta", "--objective", "Ship beta"]);
    for _ in 0..6 {
        fixture.ok(&["stage", "advance", "--json"]);
    }
    fixture.ok(&["session", "new", "gamma", "--objective", "Ship gamma"]);
    let shown = text(&fixture, &["next"]);
    let line = shown
        .lines()
        .find(|line| line.starts_with("Archive: "))
        .unwrap_or_else(|| panic!("{shown}"));
    let (before, command) = line.split_once(" Run: ").unwrap();
    assert!(
        before.contains("1 more archived session folder(s) wait too"),
        "{line}"
    );
    assert!(
        command.starts_with("git add -- ") && command.ends_with("chough doctor --fix"),
        "{line}"
    );
    let output = run_printed(&fixture, command);
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(
        !said.contains("syntax error")
            && !said.contains("not found")
            && !said.contains("unexpected"),
        "{command}: {said}"
    );
    let (_, files) = last_commit(&fixture);
    let story = format!(".chough/archive/sessions/{first}.md");
    assert!(files.contains(&story), "{files:?}");
    assert!(
        !fixture.exists(&format!(".chough/sessions/{first}")),
        "{said}"
    );
}

/// REQ-cli-021 (#371, tester2 on Apple Git): the printed command stages the archived
/// story with a journal post and without one, so the commit holds it and the finish
/// leaves it tracked; the message names the post only when there is one.
#[cfg(unix)]
#[test]
fn the_printed_command_commits_the_story_with_or_without_a_journal_post() {
    for with_post in [true, false] {
        let fixture = Fixture::new();
        let id = archived_and_left(&fixture);
        if !with_post {
            for entry in std::fs::read_dir(fixture.root().join("knowledge/journal")).unwrap() {
                let path = entry.unwrap().path();
                if path.extension().is_some_and(|extension| extension == "md") {
                    std::fs::remove_file(path).unwrap();
                }
            }
        }
        fixture.write(&format!(".chough/sessions/{id}/.DS_Store"), "finder\n");
        let view = fixture.ok(&["next", "--json"]);
        let command = view["next_valid_action"]["command"]
            .as_str()
            .unwrap()
            .to_string();
        assert!(!command.contains("exclude"), "{command}");
        let output = run_printed(&fixture, &command);
        // The fixture installs no merge drivers, so doctor still reports `merge_drivers`
        // after the finish; the commit and the finish are what this checks.
        let report = String::from_utf8_lossy(&output.stdout);
        assert!(
            report.contains("\"kind\": \"unfinished_archive\"")
                && report.contains("\"status\": \"fixed\""),
            "{command}: {report}{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let (subject, files) = last_commit(&fixture);
        let story = format!(".chough/archive/sessions/{id}.md");
        assert!(files.contains(&story), "with_post {with_post}: {files:?}");
        assert_eq!(subject.contains("journal post"), with_post, "{subject}");
        assert!(
            !files.iter().any(|file| file.ends_with(".DS_Store")),
            "{files:?}"
        );
        let tracked = std::process::Command::new("git")
            .current_dir(fixture.root())
            .args(["ls-files", "--error-unmatch", &story])
            .output()
            .unwrap();
        assert!(tracked.status.success(), "the story is not tracked");
        assert!(!fixture.exists(&format!(".chough/sessions/{id}")));
    }
}
