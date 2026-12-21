//! Chough without SpecSync (#388): in a project with no SpecSync configuration, or in a
//! session that records `no_native_change`, gates drive nothing by default and close as
//! the human's decision (REQ-cli-030, REQ-records-008), a person needs no
//! `specsync_actor` until a native step runs as them (REQ-records-008), cases link no
//! requirement (REQ-cli-009), a passing `evidence add` counts at test (REQ-cli-038),
//! `next` shows a Run: line at every main stage (REQ-cli-076), and a stage move replaces
//! the next action written for the stage it leaves (REQ-cli-021).

mod common;

use common::Fixture;
use serde_json::Value;

/// One configured human with no `specsync_actor`.
const HUMAN: &str = "[[human]]\nname = \"SYNTHETIC Person\"\naliases = [\"SYNTHETIC-human\"]\n";

fn relay(gate: &str) -> Vec<String> {
    [
        "checkpoint",
        "--close-gate",
        gate,
        "--decided-by",
        "SYNTHETIC-human",
        "--words",
        "yes, go",
        "--where",
        "SYNTHETIC chat, 2026-12-21",
        "--recorded-by",
        "SYNTHETIC-agent",
    ]
    .map(String::from)
    .to_vec()
}

fn args(list: &[String]) -> Vec<&str> {
    list.iter().map(String::as_str).collect()
}

/// A project with no SpecSync configuration, the SpecSync stand-in installed so any
/// call to it is counted, and one configured human with no `specsync_actor`.
#[cfg(unix)]
fn plain() -> Fixture {
    let fixture = Fixture::new();
    fixture.stubs();
    fixture.init();
    fixture.write(".chough/local/identity.toml", HUMAN);
    fixture.write(".stub-count", "");
    fixture
}

/// Whether the SpecSync stand-in ran since the count started.
fn specsync_ran(fixture: &Fixture) -> bool {
    fixture.exists(".stub-calls") && !fixture.read(".stub-calls").trim().is_empty()
}

fn move_to(fixture: &Fixture, stage: &str) {
    while fixture.checkpoint()["stage"]["current"] != stage {
        let current = fixture.checkpoint()["stage"]["current"]
            .as_str()
            .unwrap()
            .to_string();
        if current == "design" {
            fixture.ok(&[
                "stage",
                "skip",
                "--json",
                "--reason",
                "SYNTHETIC: no visuals",
            ]);
        } else {
            fixture.ok(&["stage", "advance", "--json"]);
        }
    }
}

fn gates(fixture: &Fixture) -> Value {
    fixture.ok(&["next", "--json"])["gates"].clone()
}

fn next_action(fixture: &Fixture) -> Value {
    fixture.ok(&["next", "--json"])["next_valid_action"].clone()
}

/// REQ-cli-030, REQ-records-008 (#388), TC-cli-gates-drive-nothing-without-specsync:
/// without SpecSync, gates at plan and accept drive nothing by default and close as a
/// person with no `specsync_actor`, running nothing.
#[cfg(unix)]
#[test]
fn without_specsync_gates_at_plan_and_accept_drive_nothing_and_close_as_the_human() {
    let fixture = plain();
    move_to(&fixture, "plan");
    fixture.ok(&["checkpoint", "--awaiting-human", "Approve the plan"]);
    assert_eq!(
        gates(&fixture),
        serde_json::json!([{"gate": "Approve the plan", "holds": "plan", "drives": "none"}])
    );
    fixture.ok(&args(&relay("Approve the plan")));
    assert!(
        fixture.checkpoint()["awaiting_human"]
            .as_array()
            .unwrap()
            .is_empty()
    );
    let left = fixture.checkpoint()["next_action"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(
        left.contains("closed") && !left.contains("no native"),
        "the decision reads as a closed gate: {left}"
    );

    move_to(&fixture, "accept");
    fixture.ok(&["checkpoint", "--awaiting-human", "Review the work"]);
    assert_eq!(gates(&fixture)[0]["drives"], "none");
    // A gate moved to accept without --drives drives nothing too.
    fixture.ok(&[
        "checkpoint",
        "--awaiting-human",
        "Second look",
        "--holds",
        "accept",
    ]);
    fixture.ok(&[
        "checkpoint",
        "--move-gate",
        "Second look",
        "--holds",
        "plan",
    ]);
    fixture.ok(&[
        "checkpoint",
        "--move-gate",
        "Second look",
        "--holds",
        "accept",
    ]);
    assert_eq!(gates(&fixture)[1]["drives"], "none");
    fixture.ok(&args(&relay("Review the work")));
    fixture.ok(&args(&relay("Second look")));
    assert!(!specsync_ran(&fixture), "SpecSync ran");
    fixture.ok(&["stage", "advance", "--json"]);
    assert!(!specsync_ran(&fixture), "SpecSync ran");
}

/// REQ-records-008 (#388), TC-records-no-native-change-closes-a-scope-gate: a gate that
/// drives approval, opened before the session recorded `--no-native-change`, closes as
/// the human's decision with no native step and no `refused:no-native-change`.
#[cfg(unix)]
#[test]
fn a_scope_gate_opened_before_no_native_change_closes_with_no_native_step() {
    let fixture = Fixture::new();
    fixture.stubs();
    fixture.native("approved");
    fixture.init();
    fixture.write(".chough/local/identity.toml", HUMAN);
    move_to(&fixture, "plan");
    fixture.ok(&["checkpoint", "--awaiting-human", "Approve the scope"]);
    // A review gate for later, opened while a native change could still apply.
    fixture.ok(&[
        "checkpoint",
        "--awaiting-human",
        "Review the work",
        "--holds",
        "accept",
        "--drives",
        "review",
    ]);
    assert_eq!(gates(&fixture)[0]["drives"], "approve");
    assert_eq!(gates(&fixture)[1]["drives"], "review");
    fixture.ok(&[
        "checkpoint",
        "--no-native-change",
        "SYNTHETIC: a docs-only change with no spec",
    ]);
    // After it, a new gate at plan drives nothing by default.
    fixture.ok(&["checkpoint", "--awaiting-human", "Approve the wording"]);
    assert_eq!(gates(&fixture)[2]["drives"], "none");
    fixture.write(".stub-count", "");
    let next_action = |fixture: &Fixture| {
        fixture.checkpoint()["next_action"]
            .as_str()
            .unwrap()
            .to_string()
    };
    // Each close is the human's decision on a gate that drives nothing: no native step,
    // and no decision the human did not make.
    fixture.ok(&args(&relay("Approve the scope")));
    fixture.ok(&args(&relay("Approve the wording")));
    let left = next_action(&fixture);
    assert!(
        left.contains("closed") && !left.contains("no native") && !left.contains("(approved)"),
        "{left}"
    );
    let decisions = fixture.checkpoint()["decisions"].to_string();
    assert!(
        !decisions.contains("specsync change approve") && !decisions.contains("--no-native"),
        "{decisions}"
    );
    move_to(&fixture, "accept");
    // A --verdict does not apply to a gate that drives nothing.
    let refused =
        fixture.fails(&[&args(&relay("Review the work"))[..], &["--verdict", "pass"]].concat());
    assert!(
        refused.contains("refused:verdict-not-applicable"),
        "{refused}"
    );
    fixture.ok(&args(&relay("Review the work")));
    let left = next_action(&fixture);
    assert!(
        left.contains("closed") && !left.contains("review pass") && !left.contains("change ship"),
        "the review gate records no review: {left}"
    );
    assert!(!specsync_ran(&fixture), "SpecSync ran");
}

/// REQ-records-008 (#388), TC-records-specsync-actor-missing: a native step as a person
/// with no `specsync_actor` is refused before anything runs or is written.
#[cfg(unix)]
#[test]
fn a_native_step_as_a_person_without_a_specsync_actor_is_refused() {
    let fixture = Fixture::new();
    fixture.stubs();
    fixture.native("approved");
    fixture.init();
    fixture.ok(&["checkpoint", "--native-change", "human-change"]);
    fixture.write(".chough/local/identity.toml", HUMAN);
    move_to(&fixture, "plan");
    fixture.ok(&["checkpoint", "--awaiting-human", "Approve the scope"]);
    let before = fixture.checkpoint();
    let record = fixture.read(&fixture.session_file());
    fixture.write(".stub-count", "");
    let refused = fixture.fails(&args(&relay("Approve the scope")));
    assert!(
        refused.contains("refused:specsync-actor-missing")
            && refused.contains("SYNTHETIC Person")
            && refused.contains("specsync_actor"),
        "{refused}"
    );
    assert!(!specsync_ran(&fixture), "SpecSync ran");
    assert_eq!(fixture.checkpoint(), before, "nothing was written");
    assert_eq!(
        fixture.read(&fixture.session_file()),
        record,
        "the session record is byte-identical"
    );
}

const CASES: &str = "profile = \"chough-testing/1\"\nmodule = \"cli\"\n\n[[case]]\nid = \"TC-cli-plain-check\"\ntitle = \"A plain check\"\nstatus = \"active\"\ntrack = \"functional\"\nmethod = \"manual\"\ncriteria = [\"LIFE-1\"]\nrequirements = []\nenvironments = [\"local\"]\nartifacts = [\"reviewer-note\"]\nsetup = [\"Fixture\"]\nsteps = [\"Look\"]\nexpected = [\"It is right\"]\n";

/// REQ-cli-009 (#388), TC-cli-cases-without-specsync: a case may link no requirement
/// without a SpecSync configuration, and must link one with it.
#[cfg(unix)]
#[test]
fn a_case_links_no_requirement_only_without_specsync() {
    let fixture = plain();
    fixture.write(".chough/cases/cli.cases.toml", CASES);
    let checked = fixture.ok(&["cases", "check"]);
    assert_eq!(checked["valid"], true, "{checked}");

    fixture.native("approved");
    let refused = fixture.fails(&["cases", "check"]);
    assert!(
        refused.contains("requirements must not be empty"),
        "{refused}"
    );
    // With SpecSync, a retired case is held to it too, as before.
    fixture.write(
        ".chough/cases/cli.cases.toml",
        &CASES.replace("status = \"active\"", "status = \"retired\""),
    );
    let refused = fixture.fails(&["cases", "list"]);
    assert!(
        refused.contains("requirements must not be empty"),
        "{refused}"
    );

    let blank = Fixture::new();
    blank.stubs();
    blank.init();
    blank.write(
        ".chough/cases/cli.cases.toml",
        &CASES.replace("requirements = []", "requirements = [\" \"]"),
    );
    let refused = blank.fails(&["cases", "check"]);
    assert!(refused.contains("must not be blank"), "{refused}");
}

fn evidence(fixture: &Fixture, outcome: &str) {
    fixture.commit("SYNTHETIC: the work");
    fixture.ok(&[
        "evidence",
        "add",
        "--criterion",
        "LIFE-1",
        "--kind",
        "product-test",
        "--outcome",
        outcome,
        "--environment",
        "local",
        "--method",
        "manual",
        "--track",
        "functional",
        "--summary",
        &format!("SYNTHETIC manual check, {outcome}"),
    ]);
}

/// REQ-cli-038 (#388), TC-cli-manual-evidence-counts-without-a-native-change: at test
/// with no native change and no case, a passing `evidence add` is the test evidence.
#[cfg(unix)]
#[test]
fn a_passing_evidence_add_counts_at_test_without_a_native_change() {
    let fixture = plain();
    move_to(&fixture, "test");
    let action = next_action(&fixture);
    assert!(
        action["command"]
            .as_str()
            .is_some_and(|command| command.starts_with("chough cases run")),
        "{action}"
    );
    evidence(&fixture, "passed");
    let action = next_action(&fixture);
    assert_eq!(action["command"], "chough stage advance", "{action}");
    assert!(
        !action["action"]
            .as_str()
            .unwrap()
            .contains("Every referenced case"),
        "{action}"
    );
    // A later failing observation takes it back.
    std::thread::sleep(std::time::Duration::from_millis(1100));
    evidence(&fixture, "failed");
    let action = next_action(&fixture);
    assert!(
        action["command"]
            .as_str()
            .is_some_and(|command| command.starts_with("chough cases run")),
        "{action}"
    );
}

/// REQ-cli-076 (#388), TC-cli-run-lines-without-specsync: without SpecSync, `next` shows
/// a Run: line naming `chough stage advance` at plan, build and accept, and no SpecSync
/// step.
#[cfg(unix)]
#[test]
fn next_shows_a_run_line_at_plan_build_and_accept_without_specsync() {
    let fixture = plain();
    for stage in ["plan", "build", "accept"] {
        move_to(&fixture, stage);
        let text = fixture.ok_text(&["next"]);
        assert!(
            text.contains("Run: chough stage advance"),
            "{stage}: {text}"
        );
        assert!(!text.contains("specsync change"), "{stage}: {text}");
        if stage == "accept" {
            continue;
        }
        if stage == "build" {
            evidence(&fixture, "passed");
        }
    }
}

/// REQ-cli-021 (#388), TC-cli-stage-move-replaces-the-next-action: a next action the agent
/// wrote is for the stage it was written in, and a move replaces it.
#[cfg(unix)]
#[test]
fn a_stage_move_replaces_a_next_action_the_agent_wrote() {
    let fixture = plain();
    fixture.ok(&[
        "checkpoint",
        "--next-action",
        "SYNTHETIC: confirm the intent",
    ]);
    fixture.ok(&["stage", "advance", "--json"]);
    assert_eq!(fixture.checkpoint()["next_action"], "Continue design");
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
    assert_eq!(fixture.checkpoint()["next_action"], "Continue plan");
    // A move back keeps it: the agent's note still applies to the work it returns to.
    fixture.ok(&["checkpoint", "--next-action", "SYNTHETIC: finish the plan"]);
    fixture.ok(&[
        "stage",
        "back",
        "--json",
        "--to",
        "design",
        "--reason",
        "SYNTHETIC: revisit",
    ]);
    assert_eq!(
        fixture.checkpoint()["next_action"],
        "SYNTHETIC: finish the plan"
    );
}
