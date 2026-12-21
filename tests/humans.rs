//! A human's gate decision drives the native approval or review as that human
//! (REQ-records-008, #236), and an open gate holds only the stage it names
//! (REQ-cli-030, #237).

mod common;

use common::{Fixture, USER_CONFIG};
use serde_json::Value;
use std::collections::BTreeMap;
use std::path::Path;

const ID: &str = "human-change";
const SCOPE: &str = "Scope approval";
const REVIEW: &str = "Implementation review";
const HUMANS: &str = "[[human]]\nname = \"SYNTHETIC Person\"\naliases = [\"SYNTHETIC-human\"]\nspecsync_actor = \"SYNTHETIC-actor\"\n";

/// A project with SpecSync stubbed, a native change recorded, one configured human and
/// the stub's calls counted from here.
#[cfg(unix)]
fn project() -> Fixture {
    let fixture = Fixture::new();
    fixture.stubs();
    fixture.native("approved");
    fixture.init();
    fixture.ok(&["checkpoint", "--native-change", ID]);
    fixture.write(".chough/local/identity.toml", HUMANS);
    fixture.write(".stub-count", "");
    fixture
}

fn relay(gate: &str, who: &str) -> Vec<String> {
    [
        "checkpoint",
        "--close-gate",
        gate,
        "--decided-by",
        who,
        "--words",
        "yes, go",
        "--where",
        "SYNTHETIC chat, 2026-11-11",
        "--recorded-by",
        "SYNTHETIC-agent",
    ]
    .map(String::from)
    .to_vec()
}

fn args(list: &[String]) -> Vec<&str> {
    list.iter().map(String::as_str).collect()
}

/// The stub's calls since the count started, one line each.
fn calls(fixture: &Fixture) -> Vec<String> {
    if !fixture.exists(".stub-calls") {
        return vec![];
    }
    fixture
        .read(".stub-calls")
        .lines()
        .map(String::from)
        .collect()
}

/// Every file under `.chough/` except local state, by path.
fn records(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(root: &Path, relative: &str, out: &mut BTreeMap<String, Vec<u8>>) {
        let Ok(entries) = std::fs::read_dir(root.join(relative)) else {
            return;
        };
        for entry in entries.flatten() {
            let name = format!("{relative}/{}", entry.file_name().to_string_lossy());
            if name.starts_with(".chough/local") {
                continue;
            }
            if entry.path().is_dir() {
                walk(root, &name, out);
            } else {
                out.insert(name, std::fs::read(entry.path()).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, ".chough", &mut out);
    out
}

fn decisions(fixture: &Fixture) -> Vec<String> {
    fixture.checkpoint()["decisions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|decision| decision.as_str().unwrap().to_string())
        .collect()
}

#[cfg(unix)]
#[test]
fn a_scope_gate_runs_the_approval_once_as_the_configured_human() {
    let fixture = project();
    fixture.ok(&["checkpoint", "--awaiting-human", SCOPE, "--holds", "plan"]);
    // The gate-opened entry records what the gate holds and drives (REQ-cli-030).
    let text = fixture.read(&fixture.session_file());
    assert!(
        text.contains(&format!(" · gate-opened · intent → intent · {SCOPE} ^"))
            && text.contains("  - holds: plan\n  - drives: approve\n"),
        "{text}"
    );
    let gates = fixture.ok(&["next", "--json"])["gates"].clone();
    assert_eq!(
        gates,
        serde_json::json!([{"gate": SCOPE, "holds": "plan", "drives": "approve"}])
    );
    let _ = std::fs::remove_file(fixture.root().join(".stub-calls"));
    let closed = fixture.ok(&args(&relay(SCOPE, "SYNTHETIC-human")));
    let calls = calls(&fixture);
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert!(
        calls[0].starts_with(&format!(
            "change approve {ID} --actor=SYNTHETIC-actor --note=Approved by SYNTHETIC Person at the Chough gate \"{SCOPE}\": \"yes, go\" (SYNTHETIC chat, 2026-11-11). Relayed and recorded by SYNTHETIC-agent at "
        )),
        "{calls:?}"
    );
    // #249 (REQ-records-008): the relay also goes to SpecSync 6.3.0's own fields, so its
    // approval record holds the relayed decision.
    assert!(
        calls[0].ends_with(
            "; a relayed claim, not authenticated. --words=yes, go --where=SYNTHETIC chat, 2026-11-11 --recorded-by=SYNTHETIC-agent"
        ),
        "{calls:?}"
    );
    let step = &closed["relayed_decision"]["native_step"];
    // REQ-cli-090 (#544): the report names the passthrough the gate close drove,
    // never an approve command run as the human.
    assert_eq!(
        step["ran"],
        "native approval driven by the gate close as SYNTHETIC-actor (relayed: human words quoted above, recorded by SYNTHETIC-agent; a relayed claim, not authenticated)"
    );
    assert_eq!(step["human"], "SYNTHETIC Person");
    assert_eq!(
        fixture.checkpoint()["awaiting_human"],
        serde_json::json!([])
    );
    let decision = decisions(&fixture).pop().unwrap();
    assert!(
        decision.ends_with("; native approval driven by the gate close as SYNTHETIC-actor (relayed: human words quoted above, recorded by SYNTHETIC-agent; a relayed claim, not authenticated)"),
        "{decision}"
    );
}

/// fix-436 (display name in the decision text): closing through an alias renders the
/// configured display name, while the relay keeps the typed value as its audit trail.
#[cfg(unix)]
#[test]
fn an_alias_close_renders_the_configured_display_name_in_the_decision() {
    let fixture = project();
    fixture.ok(&["checkpoint", "--awaiting-human", SCOPE, "--holds", "plan"]);
    let _ = std::fs::remove_file(fixture.root().join(".stub-calls"));
    let closed = fixture.ok(&args(&relay(SCOPE, "SYNTHETIC-human")));
    let decision = decisions(&fixture).pop().unwrap();
    assert!(
        decision.starts_with(&format!(
            "SYNTHETIC Person decided \"{SCOPE}\": \"yes, go\""
        )),
        "{decision}"
    );
    assert_eq!(
        closed["relayed_decision"]["relayed_by"]["decided_by"],
        "SYNTHETIC-human"
    );
}

/// fix-436 (display name in the decision text): closing through the display name
/// itself renders it unchanged.
#[cfg(unix)]
#[test]
fn an_exact_name_close_renders_the_display_name_unchanged() {
    let fixture = project();
    fixture.ok(&["checkpoint", "--awaiting-human", SCOPE, "--holds", "plan"]);
    let _ = std::fs::remove_file(fixture.root().join(".stub-calls"));
    let _closed = fixture.ok(&args(&relay(SCOPE, "SYNTHETIC Person")));
    let decision = decisions(&fixture).pop().unwrap();
    assert!(
        decision.starts_with(&format!(
            "SYNTHETIC Person decided \"{SCOPE}\": \"yes, go\""
        )),
        "{decision}"
    );
}

#[cfg(unix)]
#[test]
fn a_review_gate_needs_a_verdict_and_runs_the_review_with_it() {
    let fixture = project();
    fixture.ok(&[
        "checkpoint",
        "--awaiting-human",
        REVIEW,
        "--holds",
        "accept",
    ]);
    let _ = std::fs::remove_file(fixture.root().join(".stub-calls"));
    let before = records(fixture.root());
    let refused = fixture.fails(&args(&relay(REVIEW, "SYNTHETIC-human")));
    assert!(refused.contains("refused:verdict-required"), "{refused}");
    assert_eq!(records(fixture.root()), before);
    assert!(calls(&fixture).is_empty());
    let mut with = relay(REVIEW, "SYNTHETIC-human");
    with.extend(["--verdict".into(), "block".into()]);
    fixture.ok(&args(&with));
    // #249 (REQ-records-008): the review carries the relay in SpecSync 6.3.0's fields.
    assert_eq!(
        calls(&fixture),
        [format!(
            "change review {ID} --reviewer=SYNTHETIC-actor --verdict=block --words=yes, go --where=SYNTHETIC chat, 2026-11-11 --recorded-by=SYNTHETIC-agent"
        )]
    );
    let decision = decisions(&fixture).pop().unwrap();
    assert!(
        decision.ends_with("as SYNTHETIC-actor with verdict block"),
        "{decision}"
    );
}

/// #249 review (REQ-records-008): `checkpoint --close-gate` accepts relay words that start
/// with `-`, and the native review gets each relay field joined to its flag, so SpecSync's
/// parser reads `-x, go` as the words, not as a flag.
#[cfg(unix)]
#[test]
fn a_relay_that_starts_with_a_hyphen_reaches_the_native_review_joined_to_its_flag() {
    let fixture = project();
    fixture.ok(&[
        "checkpoint",
        "--awaiting-human",
        REVIEW,
        "--holds",
        "accept",
    ]);
    let _ = std::fs::remove_file(fixture.root().join(".stub-calls"));
    let mut with = relay(REVIEW, "SYNTHETIC-human");
    let words = with.iter().position(|value| value == "yes, go").unwrap();
    with[words] = "-x, go".into();
    with.extend(["--verdict".into(), "pass".into()]);
    fixture.ok(&args(&with));
    assert_eq!(
        calls(&fixture),
        [format!(
            "change review {ID} --reviewer=SYNTHETIC-actor --verdict=pass --words=-x, go --where=SYNTHETIC chat, 2026-11-11 --recorded-by=SYNTHETIC-agent"
        )]
    );
}

#[cfg(unix)]
#[test]
fn no_native_closes_a_driving_gate_and_runs_nothing() {
    let fixture = project();
    fixture.ok(&[
        "checkpoint",
        "--awaiting-human",
        REVIEW,
        "--holds",
        "accept",
    ]);
    let _ = std::fs::remove_file(fixture.root().join(".stub-calls"));
    let mut changes = relay(REVIEW, "SYNTHETIC-human");
    changes.push("--no-native".into());
    fixture.ok(&args(&changes));
    assert!(calls(&fixture).is_empty());
    let decision = decisions(&fixture).pop().unwrap();
    assert!(
        decision.ends_with("; no native review ran (--no-native)"),
        "{decision}"
    );
    // A gate that drives nothing closes with no native call, still in a configured
    // human's name (REQ-records-008).
    fixture.ok(&["checkpoint", "--awaiting-human", "Name the release"]);
    fixture.ok(&args(&relay("Name the release", "SYNTHETIC-human")));
    assert!(calls(&fixture).is_empty());
    let decision = decisions(&fixture).pop().unwrap();
    assert!(
        decision.ends_with("a relayed claim, not authenticated"),
        "{decision}"
    );
}

/// F1 of the second fresh-eyes round (REQ-records-008): every gate close names a
/// configured human, whatever the gate drives and with or without `--no-native`, so an
/// intent or design approval cannot be recorded in any name.
#[cfg(unix)]
#[test]
fn every_gate_close_names_a_configured_human() {
    const INTENT: &str = "Approve the intent";
    let fixture = project();
    fixture.ok(&[
        "checkpoint",
        "--awaiting-human",
        INTENT,
        "--holds",
        "intent",
    ]);
    fixture.ok(&[
        "checkpoint",
        "--awaiting-human",
        REVIEW,
        "--holds",
        "accept",
    ]);
    let _ = std::fs::remove_file(fixture.root().join(".stub-calls"));
    let before = records(fixture.root());
    let stranger = "someone not configured";
    let refused = fixture.fails(&args(&relay(INTENT, stranger)));
    assert!(
        refused.contains("refused:human-identity-unknown"),
        "a gate that drives nothing took any name: {refused}"
    );
    let mut no_native = relay(REVIEW, stranger);
    no_native.push("--no-native".into());
    let refused = fixture.fails(&args(&no_native));
    assert!(
        refused.contains("refused:human-identity-unknown"),
        "--no-native took any name: {refused}"
    );
    let listed = fixture.ok(&["gate", "list", "--json"]);
    let list = listed["list"].as_str().unwrap().to_string();
    let number = listed["gates"]
        .as_array()
        .unwrap()
        .iter()
        .find(|listed| listed["gate"] == INTENT)
        .unwrap()["number"]
        .to_string();
    let refused = fixture.fails(&[
        "gate",
        "record",
        &list,
        "--gates",
        &number,
        "--decided-by",
        stranger,
        "--words",
        "yes",
        "--where",
        "SYNTHETIC chat",
        "--recorded-by",
        "SYNTHETIC-agent",
    ]);
    assert!(
        refused.contains("refused:human-identity-unknown"),
        "gate record took any name: {refused}"
    );
    assert!(calls(&fixture).is_empty(), "a SpecSync process started");
    assert_eq!(records(fixture.root()), before, "something was written");
    // A configured human closes both, and still nothing native runs.
    fixture.ok(&args(&relay(INTENT, "SYNTHETIC-human")));
    let mut no_native = relay(REVIEW, "SYNTHETIC-human");
    no_native.push("--no-native".into());
    fixture.ok(&args(&no_native));
    assert!(calls(&fixture).is_empty());
    assert_eq!(
        fixture.checkpoint()["awaiting_human"],
        serde_json::json!([])
    );
}

#[cfg(unix)]
#[test]
fn a_specsync_refusal_passes_through_and_nothing_is_written() {
    let fixture = project();
    fixture.ok(&["checkpoint", "--awaiting-human", SCOPE, "--holds", "plan"]);
    fixture.write(".stub-fail", "");
    let before = records(fixture.root());
    let output = fixture.run(&args(&relay(SCOPE, "SYNTHETIC-human")));
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "status failed\n");
    assert_eq!(records(fixture.root()), before, "something was written");
    std::fs::remove_file(fixture.root().join(".stub-fail")).unwrap();
    assert_eq!(
        fixture.checkpoint()["awaiting_human"],
        serde_json::json!([SCOPE])
    );
}

#[cfg(unix)]
#[test]
fn an_unknown_or_ambiguous_human_is_refused_before_anything_runs() {
    let fixture = project();
    fixture.ok(&["checkpoint", "--awaiting-human", SCOPE, "--holds", "plan"]);
    let _ = std::fs::remove_file(fixture.root().join(".stub-calls"));
    let before = records(fixture.root());
    let refused = fixture.fails(&args(&relay(SCOPE, "nobody")));
    assert!(
        refused.contains("refused:human-identity-unknown"),
        "{refused}"
    );
    assert!(refused.contains(".chough/local/identity.toml"), "{refused}");
    assert!(refused.contains("XDG_CONFIG_HOME"), "{refused}");
    fixture.write(
        ".chough/local/identity.toml",
        &format!("{HUMANS}\n[[human]]\nname = \"Twin\"\naliases = [\"synthetic-human\"]\nspecsync_actor = \"twin\"\n"),
    );
    let refused = fixture.fails(&args(&relay(SCOPE, "SYNTHETIC-human")));
    assert!(refused.contains("names 2 configured humans"), "{refused}");
    assert!(calls(&fixture).is_empty(), "a SpecSync process started");
    assert_eq!(records(fixture.root()), before);
}

#[cfg(unix)]
#[test]
fn the_project_file_overrides_the_user_file() {
    let fixture = project();
    std::fs::remove_file(fixture.root().join(".chough/local/identity.toml")).unwrap();
    fixture.write(
        &format!("{USER_CONFIG}/chough/identity.toml"),
        "[[human]]\nname = \"From the user file\"\naliases = [\"SYNTHETIC-human\"]\nspecsync_actor = \"user-actor\"\n",
    );
    for gate in ["First scope", "Second scope"] {
        fixture.ok(&["checkpoint", "--awaiting-human", gate, "--holds", "plan"]);
    }
    let _ = std::fs::remove_file(fixture.root().join(".stub-calls"));
    fixture.ok(&args(&relay("First scope", "SYNTHETIC-human")));
    assert!(
        calls(&fixture)[0].contains("--actor=user-actor "),
        "{:?}",
        calls(&fixture)
    );
    fixture.write(".chough/local/identity.toml", HUMANS);
    let _ = std::fs::remove_file(fixture.root().join(".stub-calls"));
    fixture.ok(&args(&relay("Second scope", "SYNTHETIC-human")));
    assert!(
        calls(&fixture)[0].contains("--actor=SYNTHETIC-actor "),
        "{:?}",
        calls(&fixture)
    );
}

#[cfg(unix)]
#[test]
fn one_gate_record_runs_at_most_one_native_step() {
    let fixture = project();
    for (gate, holds) in [
        (SCOPE, "plan"),
        ("Second scope", "plan"),
        ("Name it", "intent"),
    ] {
        fixture.ok(&["checkpoint", "--awaiting-human", gate, "--holds", holds]);
    }
    let listed = fixture.ok(&["gate", "list", "--json"]);
    let list = listed["list"].as_str().unwrap().to_string();
    let number = |gate: &str| {
        listed["gates"]
            .as_array()
            .unwrap()
            .iter()
            .find(|listed| listed["gate"] == gate)
            .unwrap()["number"]
            .to_string()
    };
    assert_eq!(listed["gates"][0]["drives"], "approve");
    let reply = |gates: &str| {
        [
            "gate",
            "record",
            &list,
            "--gates",
            gates,
            "--decided-by",
            "SYNTHETIC-human",
            "--words",
            "yes",
            "--where",
            "SYNTHETIC chat",
            "--recorded-by",
            "SYNTHETIC-agent",
        ]
        .map(String::from)
        .to_vec()
    };
    let _ = std::fs::remove_file(fixture.root().join(".stub-calls"));
    let before = records(fixture.root());
    let both = format!("{},{}", number(SCOPE), number("Second scope"));
    let refused = fixture.fails(&args(&reply(&both)));
    assert!(
        refused.contains("refused:several-native-steps"),
        "{refused}"
    );
    assert!(calls(&fixture).is_empty());
    assert_eq!(records(fixture.root()), before);
    // The driving gate's step runs once, first; both gates close.
    let one = format!("{},{}", number("Name it"), number(SCOPE));
    fixture.ok(&args(&reply(&one)));
    let calls = calls(&fixture);
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert!(calls[0].starts_with(&format!("change approve {ID} --actor=SYNTHETIC-actor")));
    assert_eq!(
        fixture.checkpoint()["awaiting_human"],
        serde_json::json!(["Second scope"])
    );
}

/// The fresh-eyes finding on gate record: a reply that closes a gate driving approval
/// reports the step it ran, and the approval note names the command the reply came
/// through, `chough gate record <list>`, not `chough checkpoint --close-gate`.
#[cfg(unix)]
#[test]
fn gate_record_reports_the_approval_it_ran_and_its_note_names_gate_record() {
    let fixture = project();
    fixture.ok(&["checkpoint", "--awaiting-human", SCOPE, "--holds", "plan"]);
    let listed = fixture.ok(&["gate", "list", "--json"]);
    let list = listed["list"].as_str().unwrap().to_string();
    assert_eq!(listed["gates"][0]["drives"], "approve");
    let _ = std::fs::remove_file(fixture.root().join(".stub-calls"));
    let reply = fixture.ok(&[
        "gate",
        "record",
        &list,
        "--gates",
        "1",
        "--decided-by",
        "SYNTHETIC-human",
        "--words",
        "yes, go",
        "--where",
        "SYNTHETIC chat, 2026-11-11",
        "--recorded-by",
        "SYNTHETIC-agent",
    ]);
    let closed = &reply["closed"][0];
    assert_eq!(closed["gate"], SCOPE, "{reply:#}");
    assert_eq!(
        closed["native_step"]["ran"],
        "native approval driven by the gate close as SYNTHETIC-actor (relayed: human words quoted above, recorded by SYNTHETIC-agent; a relayed claim, not authenticated)",
        "{reply:#}"
    );
    assert_eq!(
        closed["native_step"]["specsync_actor"], "SYNTHETIC-actor",
        "{reply:#}"
    );
    let calls = calls(&fixture);
    assert_eq!(calls.len(), 1, "{calls:?}");
    // #249 (REQ-records-008): the note names gate record, and the relay follows it in
    // SpecSync 6.3.0's own fields.
    assert!(
        calls[0].contains("Relayed and recorded by SYNTHETIC-agent at ")
            && calls[0].ends_with(&format!(
                " through chough gate record {list}; a relayed claim, not authenticated. --words=yes, go --where=SYNTHETIC chat, 2026-11-11 --recorded-by=SYNTHETIC-agent"
            )),
        "{calls:?}"
    );
}

/// Fresh-eyes finding F12b (REQ-cli-050, REQ-records-008): a close that runs no native
/// step says why in its `native_step`, for a gate that drives none and for a close with
/// `--no-native`, through `checkpoint --close-gate` and `gate record` alike, and nothing
/// runs.
#[cfg(unix)]
#[test]
fn a_close_that_runs_no_native_step_says_why() {
    const GO: &str = "SYNTHETIC go-ahead";
    let fixture = project();
    let drives_none =
        serde_json::json!({"ran": null, "why": "no native step ran (the gate drives none)"});
    let no_native = serde_json::json!({"ran": null, "why": "no native approval ran (--no-native)"});
    let open = || {
        fixture.ok(&["checkpoint", "--awaiting-human", GO, "--drives", "none"]);
        fixture.ok(&["checkpoint", "--awaiting-human", SCOPE, "--holds", "plan"]);
    };
    let _ = std::fs::remove_file(fixture.root().join(".stub-calls"));

    // checkpoint --close-gate, one gate at a time.
    open();
    let closed = fixture.ok(&args(&relay(GO, "SYNTHETIC-human")));
    assert_eq!(
        closed["relayed_decision"]["native_step"], drives_none,
        "{closed:#}"
    );
    let mut list = relay(SCOPE, "SYNTHETIC-human");
    list.push("--no-native".into());
    let closed = fixture.ok(&args(&list));
    assert_eq!(
        closed["relayed_decision"]["native_step"], no_native,
        "{closed:#}"
    );

    // gate record, both gates in one reply.
    open();
    let listed = fixture.ok(&["gate", "list", "--json"]);
    assert_eq!(listed["gates"][0]["gate"], GO, "{listed:#}");
    assert_eq!(listed["gates"][1]["gate"], SCOPE, "{listed:#}");
    let list = listed["list"].as_str().unwrap().to_string();
    let reply = fixture.ok(&[
        "gate",
        "record",
        &list,
        "--gates",
        "1,2",
        "--decided-by",
        "SYNTHETIC-human",
        "--words",
        "yes, go",
        "--where",
        "SYNTHETIC chat, 2026-11-11",
        "--recorded-by",
        "SYNTHETIC-agent",
        "--no-native",
    ]);
    let step = |gate: &str| {
        reply["closed"]
            .as_array()
            .unwrap()
            .iter()
            .find(|closed| closed["gate"] == gate)
            .unwrap_or_else(|| panic!("{gate} was not closed: {reply:#}"))["native_step"]
            .clone()
    };
    assert_eq!(step(GO), drives_none, "{reply:#}");
    assert_eq!(step(SCOPE), no_native, "{reply:#}");
    assert!(calls(&fixture).is_empty(), "{:?}", calls(&fixture));
}

/// #237: a gate that holds a later stage does not stop moves out of earlier ones; it
/// holds the stage it names.
#[test]
fn a_gate_holds_only_the_stage_it_names() {
    let fixture = Fixture::new();
    fixture.init();
    while fixture.checkpoint()["stage"]["current"] != "build" {
        fixture.ok(&["stage", "advance", "--json"]);
    }
    fixture.ok(&[
        "checkpoint",
        "--awaiting-human",
        "Publish the release",
        "--holds",
        "release",
    ]);
    fixture.ok(&["stage", "advance", "--json"]);
    fixture.ok(&["stage", "advance", "--json"]);
    assert_eq!(fixture.checkpoint()["stage"]["current"], "accept");
    let next = fixture.ok(&["next", "--json"]);
    assert_eq!(
        next["gates"],
        serde_json::json!([{"gate": "Publish the release", "holds": "release", "drives": "none"}])
    );
    let text = String::from_utf8_lossy(&fixture.run(&["next"]).stdout).to_string();
    assert!(
        text.contains("  - Publish the release (holds release; drives none)"),
        "{text}"
    );
    assert!(!text.contains("Waiting for a human decision"), "{text}");
    // A gate holding build stops `advance --to` from plan, which leaves build.
    fixture.ok(&[
        "stage", "reset", "--json", "--to", "plan", "--reason", "Rework",
    ]);
    fixture.ok(&[
        "checkpoint",
        "--awaiting-human",
        "Build go",
        "--holds",
        "build",
    ]);
    let before = fixture.read(&fixture.session_file());
    let refused = fixture.fails(&["stage", "advance", "--to", "accept"]);
    assert!(refused.contains("refused:awaiting-human"), "{refused}");
    assert!(refused.contains("Build go"), "{refused}");
    assert!(!refused.contains("Publish the release"), "{refused}");
    assert_eq!(fixture.read(&fixture.session_file()), before);
    fixture.ok(&["stage", "advance", "--json"]);
    assert_eq!(fixture.checkpoint()["stage"]["current"], "build");
    let waiting = fixture.ok(&["next", "--json"]);
    let action: &Value = &waiting["next_valid_action"]["action"];
    assert!(
        action
            .as_str()
            .unwrap()
            .starts_with("Waiting for a human decision: Build go."),
        "{action}"
    );
}

/// REQ-records-008: no source file, skill, template or document gives a person as the
/// default human. A configured identity names a SpecSync actor; anywhere else an actor,
/// reviewer or identity value is a placeholder, a synthetic value or an agent account.
#[test]
fn no_source_names_a_person_as_the_default_human() {
    fn files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                files(&path, out);
            } else if path.extension().is_some_and(|extension| {
                extension == "rs" || extension == "md" || extension == "toml"
            }) {
                out.push(path);
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut sources = vec![root.join("README.md")];
    for dir in ["src", "skills", "docs"] {
        files(&root.join(dir), &mut sources);
    }
    let allowed = |value: &str| {
        let value = value.trim_matches(|c| c == '"' || c == '\'' || c == '`' || c == '\\');
        value.is_empty()
            || value.starts_with('<')
            || value.starts_with('{')
            || value.starts_with('$')
            || value.starts_with("SYNTHETIC")
            || value.starts_with("SIMULATED")
            || value.starts_with('…')
            || value.starts_with("...")
            || ["corvid-agent", "corvid", "human.specsync_actor"].contains(&value)
            || value.ends_with("-t382")
    };
    let mut problems = vec![];
    for path in sources {
        let text = std::fs::read_to_string(&path).unwrap();
        for (number, line) in text.lines().enumerate() {
            for key in [
                "specsync_actor = ",
                "--actor ",
                "--reviewer ",
                "--decided-by ",
            ] {
                for (at, _) in line.match_indices(key) {
                    let value: String = line[at + key.len()..]
                        .chars()
                        .take_while(|c| !c.is_whitespace() && *c != ',' && *c != ')')
                        .collect();
                    if !allowed(&value) {
                        problems.push(format!(
                            "{}:{}: {key}{value}",
                            path.strip_prefix(root).unwrap().display(),
                            number + 1
                        ));
                    }
                }
            }
        }
    }
    assert!(
        problems.is_empty(),
        "a person or account named as an identity: {problems:#?}"
    );
}

/// The checkpoint's next action.
#[cfg(unix)]
fn next_action(fixture: &Fixture) -> String {
    fixture.checkpoint()["next_action"]
        .as_str()
        .unwrap_or_default()
        .to_string()
}

/// The next action a close leaves (fresh-eyes finding 12, t382's rule): the gate, the
/// decision, said once (F12a), and the step that decision allows, never `chough next`
/// (F3): `closed` is a gate that drives nothing and `no-native` a close with
/// --no-native.
fn closed_next(gate: &str, decision: &str) -> String {
    let (said, step) = match decision {
        "approved" => (" (approved)", "run `chough stage advance` to move on".to_string()),
        "closed" => ("", "run `chough stage advance` to move on".into()),
        "review pass" => (
            " (review pass)",
            format!("run `chough change ship {ID}` to ship"),
        ),
        "review block" => (
            " (review block)",
            "run `chough stage back --to build --reason \"<why>\"` to address the review".into(),
        ),
        "no-native" => (
            "",
            "record the next action the decision calls for with `chough checkpoint --next-action \"<action>\"`".into(),
        ),
        other => panic!("no next action for {other}"),
    };
    format!("Gate \"{gate}\" closed{said}; {step}.")
}

/// A project at plan, as the fresh-eyes tester was when the scope gate opened.
#[cfg(unix)]
fn at_plan() -> Fixture {
    let fixture = project();
    fixture.ok(&["stage", "advance", "--json"]);
    fixture.ok(&[
        "stage",
        "skip",
        "--json",
        "--reason",
        "SYNTHETIC: no visuals",
    ]);
    assert_eq!(fixture.checkpoint()["stage"]["current"], "plan");
    fixture
}

/// Fresh-eyes finding 12 (t38j, 2026-11-12): a next action set while the scope gate was
/// open ("Present the scope to tester...") went stale once the human approved, and build
/// still showed it. Closing the last open gate holding the current stage, with no
/// --next-action in the same call, replaces it, naming the gate and the decision.
#[cfg(unix)]
#[test]
fn approving_the_scope_gate_replaces_the_next_action_it_left_stale() {
    let fixture = at_plan();
    fixture.ok(&[
        "checkpoint",
        "--awaiting-human",
        SCOPE,
        "--holds",
        "plan",
        "--next-action",
        "Present the scope to SYNTHETIC-human and wait for the decision.",
    ]);
    fixture.ok(&args(&relay(SCOPE, "SYNTHETIC-human")));
    assert_eq!(next_action(&fixture), closed_next(SCOPE, "approved"));
    // The Timeline keeps the decision itself (REQ-cli-090: the passthrough sentence).
    assert!(decisions(&fixture).pop().unwrap().ends_with(
        "; native approval driven by the gate close as SYNTHETIC-actor (relayed: human words quoted above, recorded by SYNTHETIC-agent; a relayed claim, not authenticated)"
    ));
}

/// F1 of the fourth fresh-eyes round (REQ-cli-021): a gate close's next action names the
/// move its decision allows; once that move is made it is replaced with
/// `Continue <stage>` for the stage reached. Since CLI-1
/// (REQ-cli-076) the build action names the work and the move, with the
/// implementation first, so `chough next` in build never says to advance on its own.
/// The same at intent, then design.
#[cfg(unix)]
#[test]
fn a_stage_move_replaces_the_next_action_a_gate_close_left() {
    let fixture = at_plan();
    fixture.no_spec_approval(ID);
    fixture.ok(&["checkpoint", "--awaiting-human", SCOPE, "--holds", "plan"]);
    fixture.ok(&args(&relay(SCOPE, "SYNTHETIC-human")));
    assert_eq!(next_action(&fixture), closed_next(SCOPE, "approved"));
    fixture.ok(&["stage", "advance", "--json"]);
    assert_eq!(fixture.checkpoint()["stage"]["current"], "build");
    assert_eq!(next_action(&fixture), "Continue build");
    let action = fixture.ok(&["next", "--json"])["next_valid_action"]["action"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(
        action.starts_with("Continue build:")
            && action.contains("Implement within approved scope")
            && !action.contains("Continue build: Continue build"),
        "next in build: {action}"
    );

    // At intent: a gate that drives nothing, then the move to design.
    let fixture = project();
    fixture.ok(&["checkpoint", "--awaiting-human", "Approve the intent"]);
    fixture.ok(&args(&relay("Approve the intent", "SYNTHETIC-human")));
    assert_eq!(
        next_action(&fixture),
        closed_next("Approve the intent", "closed")
    );
    fixture.ok(&["stage", "advance", "--json"]);
    assert_eq!(next_action(&fixture), "Continue design");
    // A next action the agent wrote is for the stage it was written in, and a move
    // replaces it too (#388).
    fixture.ok(&[
        "checkpoint",
        "--next-action",
        "SYNTHETIC: sketch the screen",
    ]);
    fixture.ok(&[
        "stage",
        "skip",
        "--json",
        "--reason",
        "SYNTHETIC: no visuals",
    ]);
    assert_eq!(next_action(&fixture), "Continue plan");
}

/// F1 of the fourth round, continued (REQ-cli-021): a batched advance makes several moves
/// on one read, and each carries the replacement on, so the next action names the stage
/// reached, never a stage it passed through.
#[cfg(unix)]
#[test]
fn a_batched_advance_leaves_continue_for_the_stage_it_reaches() {
    let fixture = at_plan();
    fixture.no_spec_approval(ID);
    fixture.ok(&["checkpoint", "--awaiting-human", SCOPE, "--holds", "plan"]);
    fixture.ok(&args(&relay(SCOPE, "SYNTHETIC-human")));
    fixture.ok(&["stage", "advance", "--to", "test", "--json"]);
    assert_eq!(fixture.checkpoint()["stage"]["current"], "test");
    assert_eq!(next_action(&fixture), "Continue test");
}

/// The rest of t382's rule: a review gate names its verdict, a gate that drives no native
/// step or is closed with --no-native says "closed"; a next action given in the same call
/// is kept; and a close that leaves another gate holding the stage, or of a gate that
/// holds another stage, leaves the next action as it is.
#[cfg(unix)]
#[test]
fn a_gate_close_replaces_the_next_action_only_when_no_gate_holds_the_stage() {
    let fixture = at_plan();
    let stale = "SYNTHETIC: wait for the human.";
    let close = |gate: &str, extra: &[&str]| {
        let mut list = relay(gate, "SYNTHETIC-human");
        list.extend(extra.iter().map(|value| value.to_string()));
        fixture.ok(&args(&list));
    };
    let open = |gate: &str, holds: &str, drives: &str| {
        fixture.ok(&[
            "checkpoint",
            "--awaiting-human",
            gate,
            "--holds",
            holds,
            "--drives",
            drives,
            "--next-action",
            stale,
        ]);
    };
    for (gate, drives, extra, decision) in [
        (
            "SYNTHETIC review to pass",
            "review",
            &["--verdict", "pass"][..],
            "review pass",
        ),
        (
            "SYNTHETIC review to block",
            "review",
            &["--verdict", "block"][..],
            "review block",
        ),
        ("SYNTHETIC go-ahead", "none", &[][..], "closed"),
        (
            "SYNTHETIC changes requested",
            "approve",
            &["--no-native"][..],
            "no-native",
        ),
    ] {
        open(gate, "plan", drives);
        close(gate, extra);
        assert_eq!(next_action(&fixture), closed_next(gate, decision), "{gate}");
    }

    // A next action given with the close is the one kept.
    open("SYNTHETIC own next", "plan", "none");
    close(
        "SYNTHETIC own next",
        &["--next-action", "SYNTHETIC: the agent's own next"],
    );
    assert_eq!(next_action(&fixture), "SYNTHETIC: the agent's own next");

    // Another gate still holds plan: nothing changes until the last one closes.
    open("SYNTHETIC first", "plan", "none");
    open("SYNTHETIC second", "plan", "none");
    close("SYNTHETIC first", &[]);
    assert_eq!(next_action(&fixture), stale);
    close("SYNTHETIC second", &[]);
    assert_eq!(
        next_action(&fixture),
        closed_next("SYNTHETIC second", "closed")
    );

    // A gate that holds another stage does not describe the current one.
    open("SYNTHETIC later", "accept", "none");
    close("SYNTHETIC later", &[]);
    assert_eq!(next_action(&fixture), stale);
}

/// Fresh-eyes F12a (second round, 2026-11-12): a gate that drives no native step, or a
/// close with --no-native, decides nothing beyond the close, and its next action read
/// "Gate ... closed (closed)". It says "closed" once.
#[cfg(unix)]
#[test]
fn a_close_that_runs_no_native_step_says_closed_once() {
    let fixture = at_plan();
    for (gate, drives, extra) in [
        ("SYNTHETIC go-ahead", "none", &[][..]),
        (
            "SYNTHETIC changes requested",
            "approve",
            &["--no-native"][..],
        ),
    ] {
        fixture.ok(&[
            "checkpoint",
            "--awaiting-human",
            gate,
            "--holds",
            "plan",
            "--drives",
            drives,
            "--next-action",
            "SYNTHETIC: wait for the human.",
        ]);
        let mut list = relay(gate, "SYNTHETIC-human");
        list.extend(extra.iter().map(|value| value.to_string()));
        fixture.ok(&args(&list));
        let next = next_action(&fixture);
        assert!(
            next.starts_with(&format!("Gate \"{gate}\" closed")),
            "{next}"
        );
        assert_eq!(next.matches("closed").count(), 1, "{next}");
    }
}

/// Fresh-eyes F3 (second round, 2026-11-12; REQ-cli-021): after a gate closed, the next
/// action said to run `chough next`, which showed that same next action again. A close
/// that leaves no gate holding the stage names the step its decision allows: `chough
/// stage advance` after an approval or a gate that drives nothing, `chough change ship
/// <id>` after a review pass, `chough stage back --to build` after a review block, and
/// `chough checkpoint --next-action` after a --no-native close; next never names itself.
#[cfg(unix)]
#[test]
fn a_gate_close_names_the_step_its_decision_allows_never_chough_next() {
    let fixture = at_plan();
    for (gate, drives, extra, step) in [
        (SCOPE, "approve", &[][..], "`chough stage advance`"),
        (
            "SYNTHETIC go-ahead",
            "none",
            &[][..],
            "`chough stage advance`",
        ),
        (
            "SYNTHETIC review to pass",
            "review",
            &["--verdict", "pass"][..],
            "`chough change ship human-change`",
        ),
        (
            "SYNTHETIC review to block",
            "review",
            &["--verdict", "block"][..],
            "`chough stage back --to build",
        ),
        (
            "SYNTHETIC changes requested",
            "approve",
            &["--no-native"][..],
            "`chough checkpoint --next-action",
        ),
    ] {
        fixture.ok(&[
            "checkpoint",
            "--awaiting-human",
            gate,
            "--holds",
            "plan",
            "--drives",
            drives,
            "--next-action",
            "SYNTHETIC: wait for the human.",
        ]);
        let mut list = relay(gate, "SYNTHETIC-human");
        list.extend(extra.iter().map(|value| value.to_string()));
        fixture.ok(&args(&list));
        let next = next_action(&fixture);
        assert!(next.contains(step), "{gate}: {next}");
        let shown = fixture.ok(&["next", "--json"])["next_valid_action"].clone();
        for text in [next.as_str(), shown["action"].as_str().unwrap()] {
            assert!(!text.contains("`chough next`"), "{gate}: {text}");
        }
    }
}

/// The list and number `gate list` gives the open gate `gate`.
#[cfg(unix)]
fn listed(fixture: &Fixture, gate: &str) -> (String, String) {
    let listed = fixture.ok(&["gate", "list", "--json"]);
    let list = listed["list"].as_str().unwrap().to_string();
    let number = listed["gates"]
        .as_array()
        .unwrap()
        .iter()
        .find(|listed| listed["gate"] == gate)
        .unwrap()["number"]
        .to_string();
    (list, number)
}

/// REQ-records-006 (#367, #380), TC-records-a-decided-by-value-is-shown-only-when-clean:
/// `gate record --decided-by` holding a leak or a control character names no configured
/// human and is refused naming what it holds, never the value; a clean unknown name is
/// still named. A close that `gate record` runs and that is refused as a leak says
/// `Error:` once.
#[cfg(unix)]
#[test]
fn a_decided_by_value_is_shown_only_when_clean() {
    let fixture = project();
    fixture.ok(&["checkpoint", "--awaiting-human", SCOPE, "--holds", "plan"]);
    let (list, number) = listed(&fixture, SCOPE);
    let before = records(fixture.root());
    let record = |who: &str, words: &str| {
        fixture.run(&[
            "gate",
            "record",
            &list,
            "--gates",
            &number,
            "--decided-by",
            who,
            "--words",
            words,
            "--where",
            "SYNTHETIC chat",
            "--recorded-by",
            "SYNTHETIC-agent",
        ])
    };
    for (who, held, secret) in [
        (
            "SYNTHETIC synthetic.person@example.com",
            "email",
            "example.com",
        ),
        ("SYNTHETIC \u{202e}nosrep", "control characters", "\u{202e}"),
    ] {
        let output = record(who, "yes");
        let text = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(!output.status.success(), "{text}");
        assert!(text.contains("refused:human-identity-unknown"), "{text}");
        assert!(!text.contains(secret), "the value was shown: {text:?}");
        assert!(
            text.contains(&format!("--decided-by, which holds {held}, names")),
            "{text}"
        );
    }
    let text = String::from_utf8_lossy(&record("nobody", "yes").stderr).into_owned();
    assert!(text.contains("--decided-by \"nobody\""), "{text}");
    assert_eq!(records(fixture.root()), before, "something was written");

    let words = concat!("ok ghp_", "abcdefghij0123456789", "abcdefghij0123");
    let output = record("SYNTHETIC-human", words);
    let text = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(!output.status.success(), "{text}");
    assert!(text.contains("refused:leak"), "{text}");
    assert_eq!(text.matches("Error:").count(), 1, "{text}");
    assert_eq!(records(fixture.root()), before, "something was written");
}

/// REQ-records-006: `gate record --redact` passes `--redact` to the close it runs, so a
/// relayed value that leaks is stored as `<redacted:<kind>>` and the gate closes, instead
/// of a refusal that says to pass `--redact`.
#[cfg(unix)]
#[test]
fn gate_record_redact_redacts_in_the_close_it_runs() {
    let fixture = project();
    fixture.ok(&["checkpoint", "--awaiting-human", SCOPE, "--holds", "plan"]);
    let (list, number) = listed(&fixture, SCOPE);
    let secret = concat!("ghp_", "abcdefghij0123456789", "abcdefghij0123");
    let words = format!("ok {secret}");
    let output = fixture.run(&[
        "--redact",
        "gate",
        "record",
        &list,
        "--gates",
        &number,
        "--decided-by",
        "SYNTHETIC-human",
        "--words",
        &words,
        "--where",
        "SYNTHETIC chat",
        "--recorded-by",
        "SYNTHETIC-agent",
    ]);
    let text = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(output.status.success(), "{text}");
    let session = fixture.read(&fixture.session_file());
    assert!(!session.contains(secret), "{session}");
    assert!(session.contains("ok <redacted:token>"), "{session}");
    assert_eq!(
        fixture.checkpoint()["awaiting_human"],
        serde_json::json!([])
    );
}

/// REQ-records-008, REQ-cli-050 (#434), TC-records-request-for-changes-rule: the
/// `--no-native` help says it is for a decision that is neither an approval nor a
/// review, names `--verdict block` for a request for changes at a review gate, and no
/// longer offers `--no-native` for one.
#[test]
fn the_no_native_help_names_verdict_block_for_a_request_for_changes_at_review() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_chough"))
        .args(["checkpoint", "--help"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let help = String::from_utf8_lossy(&output.stdout).into_owned();
    let flat = help.split_whitespace().collect::<Vec<_>>().join(" ");
    let at = flat
        .find("--no-native ")
        .expect("checkpoint --help documents --no-native");
    let described = &flat[at..flat.len().min(at + 600)];
    assert!(
        described.contains("neither an approval nor a review"),
        "{described}"
    );
    assert!(
        described.contains("--verdict block"),
        "the --no-native help does not name --verdict block: {described}"
    );
    assert!(
        !described.contains("such as a request for changes"),
        "the --no-native help still offers it for any request for changes: {described}"
    );
}

/// Generate a keypair outside the fixture's Git repository and return its 58-char
/// Algorand address.
#[cfg(unix)]
fn attest_keygen(fixture: &Fixture, key_path: &Path, label: &str, alg: &str) -> String {
    let out = fixture.ok(&[
        "attest",
        "keygen",
        "--key",
        key_path.to_str().unwrap(),
        "--label",
        label,
        "--alg",
        alg,
    ]);
    out["address"].as_str().unwrap().to_string()
}

/// Build a signed 1-hop capability chain file `[root]` outside the repository.
#[cfg(unix)]
fn write_attest_chain(
    fixture: &Fixture,
    key_path: &Path,
    subject_addr: &str,
    chain_path: &Path,
) -> Value {
    let token = fixture.ok(&[
        "attest",
        "approve",
        "--key",
        key_path.to_str().unwrap(),
        "--subject",
        subject_addr,
        "--repo",
        "CorvidLabs/chough",
        "--quest",
        "q-571",
        "--action",
        "approve",
        "--path",
        "src/**",
        "--intent",
        "Approve scope gate",
        "--ttl",
        "3600",
    ]);
    std::fs::write(
        chain_path,
        serde_json::to_string_pretty(&vec![token.clone()]).unwrap(),
    )
    .unwrap();
    token
}

/// #571 (REQ-records-018, REQ-cli-050, REQ-cli-061): closing a gate with a valid
/// `--attest-chain` verifies offline against the human's configured `pubkey` and records
/// the decision as cryptographically authenticated instead of a relayed claim, through
/// both `checkpoint --close-gate` and `gate record`.
#[cfg(unix)]
#[test]
fn authenticated_gate_close_with_valid_attest_chain() {
    let fixture = project();
    let keys = tempfile::tempdir().unwrap();
    let human_key = keys.path().join("human.key");
    let agent_key = keys.path().join("agent.key");
    let human_addr = attest_keygen(&fixture, &human_key, "SYNTHETIC-human", "ed25519+ml-dsa-65");
    let agent_addr = attest_keygen(&fixture, &agent_key, "SYNTHETIC-agent", "ed25519");

    fixture.write(
        ".chough/local/identity.toml",
        &format!(
            "[[human]]\nname = \"SYNTHETIC Person\"\naliases = [\"SYNTHETIC-human\"]\nspecsync_actor = \"SYNTHETIC-actor\"\npubkey = \"{human_addr}\"\nrequire_signed = true\n"
        ),
    );
    let chain_path = keys.path().join("chain.json");
    write_attest_chain(&fixture, &human_key, &agent_addr, &chain_path);

    // 1. checkpoint --close-gate on a gate that drives approval
    fixture.ok(&["checkpoint", "--awaiting-human", SCOPE, "--holds", "plan"]);
    let _ = std::fs::remove_file(fixture.root().join(".stub-calls"));
    let mut cmd = relay(SCOPE, "SYNTHETIC-human");
    cmd.extend(["--attest-chain".into(), chain_path.to_str().unwrap().into()]);
    let closed = fixture.ok(&args(&cmd));

    let decision = decisions(&fixture).pop().unwrap();
    assert!(
        decision.contains("authenticated via corvid-cap/v2 (chain "),
        "expected authenticated decision text: {decision}"
    );
    assert!(
        !decision.contains("relayed claim"),
        "authenticated decision must not say relayed claim: {decision}"
    );
    assert_eq!(
        closed["relayed_decision"]["attestation"]["version"],
        "corvid-cap/v2"
    );
    assert_eq!(
        closed["relayed_decision"]["attestation"]["pq_verified"],
        true
    );
    let calls = calls(&fixture);
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert!(
        calls[0].contains("authenticated via corvid-cap/v2 (chain ")
            && !calls[0].contains("relayed claim"),
        "approval note should record authenticated provenance: {calls:?}"
    );

    // 2. gate record with --attest-chain on a gate that drives none
    const INTENT_GATE: &str = "Approve intent";
    fixture.ok(&[
        "checkpoint",
        "--awaiting-human",
        INTENT_GATE,
        "--holds",
        "intent",
    ]);
    let (list, number) = listed(&fixture, INTENT_GATE);
    let reply = fixture.ok(&[
        "gate",
        "record",
        &list,
        "--gates",
        &number,
        "--decided-by",
        "SYNTHETIC-human",
        "--words",
        "yes, signed",
        "--where",
        "SYNTHETIC chat",
        "--recorded-by",
        "SYNTHETIC-agent",
        "--attest-chain",
        chain_path.to_str().unwrap(),
    ]);
    assert_eq!(reply["closed"][0]["gate"], INTENT_GATE);
    let decision = decisions(&fixture).pop().unwrap();
    assert!(
        decision.contains("authenticated via corvid-cap/v2 (chain "),
        "{decision}"
    );
    assert!(!decision.contains("relayed claim"), "{decision}");
}

/// #571 (REQ-records-018): `--attest-chain` with a wrong root issuer or tampered
/// signature refuses with `refused:invalid-attestation` and writes nothing; passing
/// `--attest-chain` when the human has no `pubkey` refuses with `refused:missing-pubkey`.
#[cfg(unix)]
#[test]
fn invalid_attest_chain_and_missing_pubkey_are_refused_with_nothing_written() {
    let fixture = project();
    let keys = tempfile::tempdir().unwrap();
    let human_key = keys.path().join("human.key");
    let rogue_key = keys.path().join("rogue.key");
    let agent_key = keys.path().join("agent.key");
    let human_addr = attest_keygen(&fixture, &human_key, "SYNTHETIC-human", "ed25519");
    let _rogue_addr = attest_keygen(&fixture, &rogue_key, "SYNTHETIC-rogue", "ed25519");
    let agent_addr = attest_keygen(&fixture, &agent_key, "SYNTHETIC-agent", "ed25519");

    let valid_chain = keys.path().join("valid.json");
    let mut token = write_attest_chain(&fixture, &human_key, &agent_addr, &valid_chain);

    // 1. Human has no pubkey configured -> refused:missing-pubkey
    fixture.ok(&["checkpoint", "--awaiting-human", SCOPE, "--holds", "plan"]);
    let _ = std::fs::remove_file(fixture.root().join(".stub-calls"));
    let before = records(fixture.root());
    let mut cmd = relay(SCOPE, "SYNTHETIC-human");
    cmd.extend([
        "--attest-chain".into(),
        valid_chain.to_str().unwrap().into(),
    ]);
    let refused = fixture.fails(&args(&cmd));
    assert!(refused.contains("refused:missing-pubkey"), "{refused}");
    assert_eq!(records(fixture.root()), before, "something was written");
    assert!(calls(&fixture).is_empty(), "a SpecSync process started");

    // Configure pubkey on the human
    fixture.write(
        ".chough/local/identity.toml",
        &format!(
            "[[human]]\nname = \"SYNTHETIC Person\"\naliases = [\"SYNTHETIC-human\"]\nspecsync_actor = \"SYNTHETIC-actor\"\npubkey = \"{human_addr}\"\n"
        ),
    );

    // 2. Wrong root issuer (signed by rogue key) -> refused:invalid-attestation
    let rogue_chain = keys.path().join("rogue.json");
    write_attest_chain(&fixture, &rogue_key, &agent_addr, &rogue_chain);
    let mut cmd = relay(SCOPE, "SYNTHETIC-human");
    cmd.extend([
        "--attest-chain".into(),
        rogue_chain.to_str().unwrap().into(),
    ]);
    let refused = fixture.fails(&args(&cmd));
    assert!(refused.contains("refused:invalid-attestation"), "{refused}");
    assert_eq!(records(fixture.root()), before, "something was written");
    assert!(calls(&fixture).is_empty(), "a SpecSync process started");

    // 3. Tampered signature -> refused:invalid-attestation on both close-gate and gate record
    token["payload"]["scope"]["quest"] = serde_json::json!("tampered-quest");
    let tampered_chain = keys.path().join("tampered.json");
    std::fs::write(
        &tampered_chain,
        serde_json::to_string_pretty(&vec![token]).unwrap(),
    )
    .unwrap();
    let mut cmd = relay(SCOPE, "SYNTHETIC-human");
    cmd.extend([
        "--attest-chain".into(),
        tampered_chain.to_str().unwrap().into(),
    ]);
    let refused = fixture.fails(&args(&cmd));
    assert!(refused.contains("refused:invalid-attestation"), "{refused}");
    assert_eq!(records(fixture.root()), before, "something was written");

    let (list, number) = listed(&fixture, SCOPE);
    let refused = fixture.fails(&[
        "gate",
        "record",
        &list,
        "--gates",
        &number,
        "--decided-by",
        "SYNTHETIC-human",
        "--words",
        "yes",
        "--where",
        "SYNTHETIC chat",
        "--recorded-by",
        "SYNTHETIC-agent",
        "--attest-chain",
        tampered_chain.to_str().unwrap(),
    ]);
    assert!(refused.contains("refused:invalid-attestation"), "{refused}");
    assert_eq!(records(fixture.root()), before, "something was written");
    assert!(calls(&fixture).is_empty(), "a SpecSync process started");
}

/// #571 (REQ-records-018): when `require_signed = true`, omitting `--attest-chain`
/// refuses with `refused:signature-required` naming the human and `--attest-chain`,
/// writing nothing and running no native step, on both `checkpoint --close-gate` and
/// `gate record`.
#[cfg(unix)]
#[test]
fn require_signed_refuses_unsigned_gate_close_with_nothing_written() {
    let fixture = project();
    let keys = tempfile::tempdir().unwrap();
    let human_key = keys.path().join("human.key");
    let human_addr = attest_keygen(&fixture, &human_key, "SYNTHETIC-human", "ed25519");
    fixture.write(
        ".chough/local/identity.toml",
        &format!(
            "[[human]]\nname = \"SYNTHETIC Person\"\naliases = [\"SYNTHETIC-human\"]\nspecsync_actor = \"SYNTHETIC-actor\"\npubkey = \"{human_addr}\"\nrequire_signed = true\n"
        ),
    );
    fixture.ok(&["checkpoint", "--awaiting-human", SCOPE, "--holds", "plan"]);
    let _ = std::fs::remove_file(fixture.root().join(".stub-calls"));
    let before = records(fixture.root());

    // checkpoint --close-gate without --attest-chain
    let refused = fixture.fails(&args(&relay(SCOPE, "SYNTHETIC-human")));
    assert!(refused.contains("refused:signature-required"), "{refused}");
    assert!(refused.contains("SYNTHETIC Person"), "{refused}");
    assert!(refused.contains("--attest-chain"), "{refused}");
    assert_eq!(records(fixture.root()), before, "something was written");
    assert!(calls(&fixture).is_empty(), "a SpecSync process started");

    // gate record without --attest-chain
    let (list, number) = listed(&fixture, SCOPE);
    let refused = fixture.fails(&[
        "gate",
        "record",
        &list,
        "--gates",
        &number,
        "--decided-by",
        "SYNTHETIC-human",
        "--words",
        "yes",
        "--where",
        "SYNTHETIC chat",
        "--recorded-by",
        "SYNTHETIC-agent",
    ]);
    assert!(refused.contains("refused:signature-required"), "{refused}");
    assert!(refused.contains("--attest-chain"), "{refused}");
    assert_eq!(records(fixture.root()), before, "something was written");
    assert!(calls(&fixture).is_empty(), "a SpecSync process started");
}

/// #571 backwards compatibility: when `require_signed` is omitted or `false`, existing
/// unsigned relayed closes continue to work and record `a relayed claim, not authenticated`.
#[cfg(unix)]
#[test]
fn unsigned_relayed_close_still_works_when_require_signed_is_false_or_omitted() {
    let fixture = project();
    fixture.write(
        ".chough/local/identity.toml",
        "[[human]]\nname = \"SYNTHETIC Person\"\naliases = [\"SYNTHETIC-human\"]\nspecsync_actor = \"SYNTHETIC-actor\"\nrequire_signed = false\n",
    );
    fixture.ok(&["checkpoint", "--awaiting-human", SCOPE, "--holds", "plan"]);
    let _ = std::fs::remove_file(fixture.root().join(".stub-calls"));
    fixture.ok(&args(&relay(SCOPE, "SYNTHETIC-human")));
    let decision = decisions(&fixture).pop().unwrap();
    assert!(
        decision.contains("a relayed claim, not authenticated"),
        "{decision}"
    );
    assert_eq!(
        fixture.checkpoint()["awaiting_human"],
        serde_json::json!([])
    );
}
