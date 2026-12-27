//! REQ-cli-057 (#171, DRIVE-20 slice 1): `chough change new`, `answer`, `check` and
//! `status` run the matching SpecSync step and pass its output, refusals and exit code
//! through unchanged. `approve` relays a human decision on a definition with a required
//! citation (REQ-cli-071) through the same steps and tests. Unix only: the stand-in
//! `specsync` is a shell script.
#![cfg(unix)]

mod common;

use common::Fixture;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

/// A `specsync` stand-in that records each argument on its own line in `.stub-argv`
/// and its working directory in `.stub-cwd`, publishes its PID in `.stub-pid` whole (a
/// complete file renamed into place, so a test polling for it never reads it empty),
/// sleeps `.stub-sleep` seconds when that file exists, then prints `.stub-out` to stdout
/// and `.stub-err` to stderr byte for byte and exits with `.stub-exit` (0 when absent).
const STUB: &str = r#"#!/bin/sh
for argument in "$@"; do printf '%s\n' "$argument"; done >.stub-argv
pwd -P >.stub-cwd
echo $$ >.stub-pid.tmp && mv .stub-pid.tmp .stub-pid
if [ -f .stub-sleep ]; then sleep "$(cat .stub-sleep)"; fi
if [ -f .stub-out ]; then cat .stub-out; fi
if [ -f .stub-err ]; then cat .stub-err >&2; fi
exit "$(cat .stub-exit 2>/dev/null || echo 0)"
"#;

fn fixture() -> Fixture {
    let fixture = Fixture::new();
    fixture.write("bin/specsync", STUB);
    fixture.executable("bin/specsync");
    fixture
}

/// Configure `SYNTHETIC-human` as a project-local human (#475): `chough change
/// approve` resolves `--actor` through the identity files like every gate close, so a
/// relay test runs the native approval as the human's SpecSync actor.
fn configured_human(fixture: &Fixture) {
    fixture.write(
        ".chough/local/identity.toml",
        "[[human]]\nname = \"SYNTHETIC Human\"\naliases = [\"SYNTHETIC-human\"]\nspecsync_actor = \"SYNTHETIC-actor\"\n",
    );
}

/// `chough --root <root> <args>` with `bin/` first on PATH and `env` set.
fn run_env(fixture: &Fixture, args: &[&str], env: &[(&str, &str)]) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_chough"));
    command.arg("--root").arg(fixture.root()).args(args);
    let mut paths = vec![fixture.root().join("bin")];
    paths.extend(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    ));
    command.env("PATH", std::env::join_paths(paths).unwrap());
    command.env_remove("CHOUGH_NATIVE_TIMEOUT_SECONDS");
    // No test reads this machine's identity file (REQ-records-008, #510): point
    // XDG_CONFIG_HOME at a folder inside the fixture, as `Fixture::run` does, before
    // the test's own `env` pairs so an explicit one still overrides it.
    command.env("XDG_CONFIG_HOME", fixture.root().join(common::USER_CONFIG));
    for (name, value) in env {
        command.env(name, value);
    }
    command.output().unwrap()
}

fn argv(fixture: &Fixture) -> Vec<String> {
    fixture
        .read(".stub-argv")
        .lines()
        .map(String::from)
        .collect()
}

fn canonical(path: &Path) -> String {
    fs::canonicalize(path).unwrap().display().to_string()
}

/// Every file under `.chough/` with its bytes.
fn dot_chough(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn walk(base: &Path, dir: &Path, files: &mut BTreeMap<String, Vec<u8>>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries {
            let path = entry.unwrap().path();
            if path.is_dir() {
                walk(base, &path, files);
            } else {
                let name = path.strip_prefix(base).unwrap().display().to_string();
                files.insert(name, fs::read(&path).unwrap());
            }
        }
    }
    let mut files = BTreeMap::new();
    walk(root, &root.join(".chough"), &mut files);
    files
}

/// Each plain step with the arguments it must pass to SpecSync, including the
/// approve relay with its composed note (REQ-cli-071).
fn steps() -> Vec<(Vec<&'static str>, Vec<&'static str>)> {
    vec![
        (
            vec![
                "change",
                "new",
                "Free shipping at the threshold",
                "--kind",
                "feature",
                "--spec",
                "shipping",
                "--spec",
                "cart",
                "--path",
                "src/shipping.rs",
                "--path",
                "tests/",
            ],
            vec![
                "change",
                "new",
                "Free shipping at the threshold",
                "--kind",
                "feature",
                "--spec",
                "shipping",
                "--spec",
                "cart",
                "--path",
                "src/shipping.rs",
                "--path",
                "tests/",
                "--json",
            ],
        ),
        (
            vec![
                "change",
                "answer",
                "free-shipping",
                "constraints",
                "No external services",
            ],
            vec![
                "change",
                "answer",
                "free-shipping",
                "constraints",
                "No external services",
                "--json",
            ],
        ),
        (
            vec!["change", "check", "free-shipping"],
            vec!["change", "check", "free-shipping", "--commit"],
        ),
        (
            vec!["change", "status", "free-shipping"],
            vec!["change", "status", "free-shipping", "--json"],
        ),
        (vec!["change", "status"], vec!["change", "status", "--json"]),
        (
            vec![
                "change",
                "approve",
                "free-shipping",
                "--actor",
                "SYNTHETIC-human",
                "--words",
                "Yes, approved.",
                "--where",
                "pi chat SYNTHETIC-session, message 2",
                "--recorded-by",
                "probe t9",
            ],
            vec![
                "change",
                "approve",
                "free-shipping",
                "--actor",
                "SYNTHETIC-actor",
                "--note",
                "relayed=yes; decided-by=SYNTHETIC-human; words=Yes, approved.; where=pi chat SYNTHETIC-session, message 2; recorded-by=probe t9",
            ],
        ),
        (
            vec![
                "change",
                "send-back",
                "free-shipping",
                "--actor",
                "SYNTHETIC-human",
                "--words",
                "Yes, send it back.",
                "--where",
                "pi chat SYNTHETIC-session, message 2",
                "--reason",
                "The declaration missed one path.",
                "--recorded-by",
                "probe t9",
            ],
            vec![
                "change",
                "send-back",
                "free-shipping",
                "--actor",
                "SYNTHETIC-actor",
                "--reason",
                "reason=The declaration missed one path.; relayed=yes; decided-by=SYNTHETIC-human; words=Yes, send it back.; where=pi chat SYNTHETIC-session, message 2; recorded-by=probe t9",
            ],
        ),
    ]
}

#[test]
fn change_new_answer_check_and_status_run_specsync_with_exact_arguments() {
    let fixture = fixture();
    configured_human(&fixture);
    for (chough, specsync) in steps() {
        let output = run_env(&fixture, &chough, &[]);
        assert!(
            output.status.success(),
            "{chough:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert_eq!(argv(&fixture), specsync, "{chough:?}");
        assert_eq!(
            fixture.read(".stub-cwd").trim_end(),
            canonical(fixture.root()),
            "{chough:?} ran outside --root"
        );
    }
}

#[test]
fn specsync_output_and_exit_code_pass_through_byte_for_byte() {
    let fixture = fixture();
    configured_human(&fixture);
    // Bytes no text handling would keep as they are: no final newline, a CR, a NUL
    // and invalid UTF-8.
    let stdout: &[u8] = b"{\"summary\":{\"state\":\"draft\"}}\r\nsecond line\0\xff";
    let stderr: &[u8] =
        b"Error: refused: the interview is unfinished\nrun `specsync change answer`";
    fs::write(fixture.root().join(".stub-out"), stdout).unwrap();
    fs::write(fixture.root().join(".stub-err"), stderr).unwrap();
    // CLI-2 (REQ-cli-076): on exit 0, `new` and `answer` add one stderr
    // Next: line after SpecSync's bytes; stdout stays SpecSync's bytes for every step.
    // This stub's stdout holds no change id, so `new` names the placeholder.
    let next_new = "Next: Record this change with `chough checkpoint --native-change <id>`, answer questions with `chough change answer <id> <question> \"<answer>\"`, then run `chough change ready <id>`. For a human scope decision use `chough checkpoint --awaiting-human \"Approve the scope of <id>\" --drives approve`; on an authorized self-driven run, record your own actor.\n";
    let next_answer = "Next: Answer remaining questions with `chough change answer free-shipping <question> \"<answer>\"` or run `chough change ready free-shipping`. For a human scope decision use `chough checkpoint --awaiting-human \"Approve the scope of free-shipping\" --drives approve`; on an authorized self-driven run, record your own actor.\n";
    // #530 (DRIVE-21): the wrapped-step annotation runs on every exit for check and
    // status, and on a refused new/answer; this stub's stderr names
    // `specsync change answer`, so it fires there. approve and send-back are
    // chough-native flows and are never annotated.
    let wrapped = "Next: the output above names `specsync change` commands; answer with `chough change answer <id> <question> \"<answer>\"` so the records land in Chough's gates.\n";
    for code in ["0", "1", "3"] {
        fixture.write(".stub-exit", code);
        for (chough, _) in steps() {
            let output = run_env(&fixture, &chough, &[]);
            assert_eq!(output.stdout, stdout, "{chough:?} stdout, exit {code}");
            let mut expected = stderr.to_vec();
            if code == "0" {
                match chough[1] {
                    "new" => expected.extend_from_slice(next_new.as_bytes()),
                    "answer" => expected.extend_from_slice(next_answer.as_bytes()),
                    _ => {}
                }
            }
            if !(code == "0" && matches!(chough[1], "new" | "answer"))
                && !matches!(chough[1], "approve" | "send-back")
            {
                expected.extend_from_slice(wrapped.as_bytes());
            }
            assert_eq!(output.stderr, expected, "{chough:?} stderr, exit {code}");
            assert_eq!(
                output.status.code(),
                Some(code.parse().unwrap()),
                "{chough:?} exit code"
            );
        }
    }
}

/// CLI-2 (REQ-cli-076): `chough change new` and `chough change answer`
/// print one stderr Next: line on exit 0, naming the change's id, the chough-native
/// next steps and the human-decision wrapper; stdout stays SpecSync's bytes, and a
/// refusal prints no Next: line.
#[test]
fn change_new_and_answer_print_one_stderr_next_line_on_success() {
    let fixture = fixture();
    fs::write(
        fixture.root().join(".stub-out"),
        b"{\"change\":{\"id\":\"free-shipping\"}}\n",
    )
    .unwrap();
    fs::write(fixture.root().join(".stub-err"), b"drafted\n").unwrap();
    let output = run_env(
        &fixture,
        &["change", "new", "Free shipping", "--spec", "shipping"],
        &[],
    );
    assert!(output.status.success());
    assert_eq!(output.stdout, b"{\"change\":{\"id\":\"free-shipping\"}}\n");
    assert_eq!(
        output.stderr,
        b"drafted\nNext: Record this change with `chough checkpoint --native-change free-shipping`, answer questions with `chough change answer free-shipping <question> \"<answer>\"`, then run `chough change ready free-shipping`. For a human scope decision use `chough checkpoint --awaiting-human \"Approve the scope of free-shipping\" --drives approve`; on an authorized self-driven run, record your own actor.\n"
    );
    // A refusal keeps SpecSync's stderr and adds no Next: line.
    fixture.write(".stub-exit", "1");
    let output = run_env(
        &fixture,
        &["change", "new", "Free shipping", "--spec", "shipping"],
        &[],
    );
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stderr, b"drafted\n");
    fixture.write(".stub-exit", "0");
    let output = run_env(
        &fixture,
        &[
            "change",
            "answer",
            "free-shipping",
            "constraints",
            "No external services",
        ],
        &[],
    );
    assert!(output.status.success());
    assert_eq!(output.stdout, b"{\"change\":{\"id\":\"free-shipping\"}}\n");
    assert_eq!(
        output.stderr,
        b"drafted\nNext: Answer remaining questions with `chough change answer free-shipping <question> \"<answer>\"` or run `chough change ready free-shipping`. For a human scope decision use `chough checkpoint --awaiting-human \"Approve the scope of free-shipping\" --drives approve`; on an authorized self-driven run, record your own actor.\n"
    );
}

/// #529: `chough change new` records the change it created as the active session's
/// native change, folding in `chough checkpoint --native-change <id>`, so the scope
/// gate's close cannot fail `refused:no-native-change` after the human answered.
/// Red before the fix: the session records no native change and the Next: line still
/// names the manual record.
#[test]
fn change_new_records_the_created_change_as_the_sessions_native_change() {
    let fixture = fixture();
    configured_human(&fixture);
    fixture.init();
    fs::write(
        fixture.root().join(".stub-out"),
        b"{\"change\":{\"id\":\"free-shipping\"}}\n",
    )
    .unwrap();
    let output = run_env(
        &fixture,
        &["change", "new", "Free shipping", "--spec", "shipping"],
        &[],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    // stdout stays SpecSync's bytes.
    assert_eq!(output.stdout, b"{\"change\":{\"id\":\"free-shipping\"}}\n");
    let session = fixture.checkpoint();
    assert_eq!(
        session["native_change"], "free-shipping",
        "the session records the created change: {session}"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Recorded this change as the session's native change"),
        "the Next: line says the session records the change: {stderr}"
    );
}

/// #529's real path: after `chough change new` recorded the change, the scope gate
/// that drives approval closes with the configured human's relay. Before the fix this
/// close refused `refused:no-native-change` — after the human had already answered.
#[test]
fn the_scope_gate_closes_after_change_new_without_a_native_change_refusal() {
    let fixture = fixture();
    configured_human(&fixture);
    fixture.init();
    fs::write(
        fixture.root().join(".stub-out"),
        b"{\"change\":{\"id\":\"free-shipping\"}}\n",
    )
    .unwrap();
    let output = run_env(
        &fixture,
        &["change", "new", "Free shipping", "--spec", "shipping"],
        &[],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let output = run_env(
        &fixture,
        &[
            "checkpoint",
            "--awaiting-human",
            "Approve the scope of free-shipping",
            "--drives",
            "approve",
            "--holds",
            "plan",
        ],
        &[],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let output = run_env(
        &fixture,
        &[
            "checkpoint",
            "--close-gate",
            "Approve the scope of free-shipping",
            "--decided-by",
            "SYNTHETIC-human",
            "--words",
            "Yes, approved.",
            "--where",
            "pi chat SYNTHETIC-session, message 2",
            "--recorded-by",
            "probe t9",
        ],
        &[],
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && !stderr.contains("refused:no-native-change"),
        "the gate closes without a native-change refusal: {stderr}"
    );
    let session = fixture.checkpoint();
    assert_eq!(session["native_change"], "free-shipping");
    let gates = session["awaiting_human"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    assert!(gates.is_empty(), "the scope gate is closed: {gates:?}");
}

/// #529: a session that already records a different native change is never silently
/// rebound: `chough change new` leaves it unchanged, warns on stderr, and still ends
/// with SpecSync's output and exit code.
#[test]
fn change_new_leaves_a_session_that_already_records_another_change() {
    let fixture = fixture();
    configured_human(&fixture);
    fixture.init();
    // Record an existing change first; the fixture has no SpecSync configuration, so
    // the checkpoint records the id with its format check alone.
    fixture.ok(&["checkpoint", "--native-change", "first-change"]);
    fs::write(
        fixture.root().join(".stub-out"),
        b"{\"change\":{\"id\":\"second-change\"}}\n",
    )
    .unwrap();
    let output = run_env(
        &fixture,
        &["change", "new", "Second", "--spec", "shipping"],
        &[],
    );
    assert!(output.status.success());
    assert_eq!(output.stdout, b"{\"change\":{\"id\":\"second-change\"}}\n");
    let session = fixture.checkpoint();
    assert_eq!(
        session["native_change"], "first-change",
        "the session keeps the change it already recorded: {session}"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("not recorded"),
        "stderr warns the created change was not recorded: {stderr}"
    );
}

/// #529 folds in `chough checkpoint --native-change`: recording a native change
/// removes a recorded `no_native_change` reason (REQ-cli-007), so the session never
/// holds both.
#[test]
fn change_new_recording_removes_a_recorded_no_native_change_reason() {
    let fixture = fixture();
    fixture.init();
    fixture.ok(&["checkpoint", "--no-native-change", "Planning only for now"]);
    fs::write(
        fixture.root().join(".stub-out"),
        b"{\"change\":{\"id\":\"free-shipping\"}}\n",
    )
    .unwrap();
    let output = run_env(
        &fixture,
        &["change", "new", "Free shipping", "--spec", "shipping"],
        &[],
    );
    assert!(output.status.success());
    let session = fixture.checkpoint();
    assert_eq!(session["native_change"], "free-shipping");
    assert!(
        session["no_native_change"].is_null(),
        "the no-native-change reason is removed: {session}"
    );
}

#[test]
fn no_change_command_writes_a_tracked_file_under_dot_chough() {
    // REQ-cli-057 as modified by REQ-cli-060: no tracked file under `.chough/` changes,
    // and under `.chough/local/` a step writes only its change's direct-write baseline.
    // approve runs through the same steps() table (REQ-cli-071), so its
    // "a tracked file under .chough/ is unchanged" criterion rests on this test.
    let fixture = fixture();
    configured_human(&fixture);
    fixture.init();
    // A checkpoint save, as in any project past init: the writer's lock creates the
    // `.gitignore` that keeps `.chough/local/` untracked.
    fixture.ok(&["checkpoint", "--next-action", "Run the change steps"]);
    // The change's workspace, which a baseline needs (A3-2).
    fixture.write(".specsync/changes/free-shipping/state.json", "{}\n");
    fixture.write(".stub-out", "{}\n");
    let split = |files: BTreeMap<String, Vec<u8>>| {
        let (local, tracked): (BTreeMap<_, _>, BTreeMap<_, _>) = files
            .into_iter()
            .partition(|(name, _)| name.starts_with(".chough/local/"));
        (tracked, local)
    };
    let (tracked_before, local_before) = split(dot_chough(fixture.root()));
    assert!(!tracked_before.is_empty(), "the fixture has a checkpoint");
    let baseline = ".chough/local/native-writes/free-shipping.json";
    for code in ["0", "1"] {
        fixture.write(".stub-exit", code);
        for (chough, specsync) in steps() {
            let _ = fs::remove_file(fixture.root().join(".stub-argv"));
            run_env(&fixture, &chough, &[]);
            // The step ran, so an unchanged .chough/ is not just a refusal.
            assert_eq!(argv(&fixture), specsync, "{chough:?} did not run SpecSync");
            let (tracked, local) = split(dot_chough(fixture.root()));
            assert_eq!(
                tracked, tracked_before,
                "{chough:?} changed a tracked file under .chough/ (exit {code})"
            );
            for (name, bytes) in &local {
                assert!(
                    local_before.get(name) == Some(bytes) || name == baseline,
                    "{chough:?} wrote {name} under .chough/local/ (exit {code})"
                );
            }
        }
    }
    // `answer` and `check` name the change, so its baseline now exists.
    assert!(
        fixture.exists(baseline),
        "no direct-write baseline after chough's own steps"
    );
}

#[test]
fn check_outlives_the_native_bound_while_status_refuses_past_it() {
    let fixture = fixture();
    fixture.write(".stub-sleep", "2");
    fixture.write(".stub-out", "{\"summary\":{\"state\":\"verifying\"}}\n");
    let bound = [("CHOUGH_NATIVE_TIMEOUT_SECONDS", "1")];

    let check = run_env(&fixture, &["change", "check", "free-shipping"], &bound);
    assert!(
        check.status.success(),
        "check was stopped by the read bound: {}",
        String::from_utf8_lossy(&check.stderr)
    );
    assert_eq!(check.stdout, b"{\"summary\":{\"state\":\"verifying\"}}\n");

    let before = dot_chough(fixture.root());
    let status = run_env(&fixture, &["change", "status", "free-shipping"], &bound);
    assert_eq!(status.status.code(), Some(1), "status past the bound");
    let error = String::from_utf8_lossy(&status.stderr);
    let retry = "CHOUGH_NATIVE_TIMEOUT_SECONDS=";
    assert!(
        error.contains("no response within 1 s") && error.contains("nothing was recorded"),
        "{error}"
    );
    assert!(
        error.contains(&format!("`{retry}"))
            && error.contains("chough change status free-shipping`"),
        "the refusal names no retry: {error}"
    );
    assert_eq!(dot_chough(fixture.root()), before);

    // The retry it names, with a longer bound, succeeds.
    let longer = error
        .split(retry)
        .nth(1)
        .and_then(|rest| rest.split_whitespace().next())
        .unwrap();
    let retried = run_env(
        &fixture,
        &["change", "status", "free-shipping"],
        &[("CHOUGH_NATIVE_TIMEOUT_SECONDS", longer)],
    );
    assert!(
        retried.status.success(),
        "the named retry failed: {}",
        String::from_utf8_lossy(&retried.stderr)
    );
    assert_eq!(retried.stdout, b"{\"summary\":{\"state\":\"verifying\"}}\n");
}

/// #476 / DRIVE-21: a native status document handing off with raw `specsync change
/// answer`/`approve` commands is annotated on stderr with the chough-native commands;
/// stdout stays SpecSync's bytes, and a document naming no handoff is annotated with
/// nothing.
#[test]
fn a_native_handoff_naming_specsync_commands_is_annotated_on_stderr() {
    let body = "{\"next_action\":\"Run specsync change answer demo-1 Q1 \\\"yes\\\" then specsync change approve demo-1\"}\n";
    let quiet_fixture = fixture();
    let fixture = fixture();
    fixture.write(".stub-out", body);
    let status = run_env(&fixture, &["change", "status", "demo-1"], &[]);
    assert!(
        status.status.success(),
        "{}",
        String::from_utf8_lossy(&status.stderr)
    );
    assert_eq!(status.stdout, body.as_bytes());
    let stderr = String::from_utf8_lossy(&status.stderr);
    assert!(stderr.contains("chough change answer"), "{stderr}");
    assert!(stderr.contains("chough change approve"), "{stderr}");

    // A document naming no native handoff is annotated with nothing.
    quiet_fixture.write(".stub-out", "{\"summary\":{\"state\":\"verifying\"}}\n");
    let status = run_env(&quiet_fixture, &["change", "status", "free-shipping"], &[]);
    assert!(status.status.success());
    assert!(
        status.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&status.stderr)
    );
}

/// #530 / DRIVE-21: a passed-through native reply naming the wrapped `check`,
/// `ship` and `new` steps by their full native prefix is annotated on stderr with
/// the chough commands, and stdout stays SpecSync's bytes.
#[test]
fn a_passed_through_hint_naming_check_ship_and_new_is_annotated_on_stderr() {
    let fixture = fixture();
    let body = "{\"summary\":{\"state\":\"approved\",\"next_action\":\"run specsync change check demo-1 --commit if needed, then specsync change ship demo-1, or cover them: specsync change new \\\"add cases\\\"\"}}\n";
    fixture.write(".stub-out", body);
    let output = run_env(&fixture, &["change", "check", "demo-1"], &[]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(output.stdout, body.as_bytes());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("chough change check <id>"), "{stderr}");
    assert!(
        stderr.contains("chough change ship <id> --close-gate"),
        "{stderr}"
    );
    assert!(stderr.contains("chough change new"), "{stderr}");
}

/// #530: a refused step keeps its exit code and SpecSync's bytes, but the re-run
/// hint on its stderr is annotated with the chough command — the case where #476's
/// annotation ran on success only and scanned stdout only.
#[test]
fn a_refused_check_annotates_the_rerun_hint_on_stderr() {
    let fixture = fixture();
    fixture.write(
        ".stub-err",
        "error: cannot check; then re-run specsync change check demo-1\n",
    );
    fixture.write(".stub-exit", "2\n");
    let output = run_env(&fixture, &["change", "check", "demo-1"], &[]);
    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("re-run specsync change check demo-1"),
        "{stderr}"
    );
    assert!(stderr.contains("chough change check <id>"), "{stderr}");
}

/// #530: `specsync change ship-status` is an unwrapped step with no chough wrapper;
/// a reply naming only it is annotated with nothing, and the matcher never labels
/// it as `ship`.
#[test]
fn a_hint_naming_only_the_unwrapped_ship_status_step_is_annotated_with_nothing() {
    let fixture = fixture();
    fixture.write(
        ".stub-out",
        "{\"summary\":{\"state\":\"approved\",\"next_action\":\"read specsync change ship-status demo-1 before shipping\"}}\n",
    );
    let output = run_env(&fixture, &["change", "status", "demo-1"], &[]);
    assert!(output.status.success());
    assert!(
        output.stderr.is_empty(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_missing_specsync_refuses_naming_install_and_the_step_to_rerun() {
    let fixture = Fixture::new();
    configured_human(&fixture);
    // A PATH with the shell tools and no specsync.
    let without = "/usr/bin:/bin";
    for (chough, _) in steps() {
        let mut command = Command::new(env!("CARGO_BIN_EXE_chough"));
        command
            .arg("--root")
            .arg(fixture.root())
            .args(&chough)
            .env("PATH", without);
        let output = command.output().unwrap();
        assert_eq!(output.status.code(), Some(1), "{chough:?}");
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(
            error.contains("`cargo install --locked specsync@6.6.0`"),
            "{chough:?} names no install: {error}"
        );
        let step = format!("`chough {}`", chough[..2].join(" "));
        assert!(
            error.contains(&step),
            "{chough:?} names no step to rerun: {error}"
        );
        assert!(output.stdout.is_empty(), "{chough:?}");
    }
    // With SpecSync installed (the stand-in on PATH), each step then succeeds.
    fixture.write("bin/specsync", STUB);
    fixture.executable("bin/specsync");
    for (chough, specsync) in steps() {
        let output = run_env(&fixture, &chough, &[]);
        assert!(output.status.success(), "{chough:?} after installing");
        assert_eq!(argv(&fixture), specsync);
    }
}

#[test]
fn sigterm_to_change_check_stops_specsync() {
    let fixture = fixture();
    fixture.write(".stub-sleep", "30");
    let mut command = Command::new(env!("CARGO_BIN_EXE_chough"));
    command
        .arg("--root")
        .arg(fixture.root())
        .args(["change", "check", "free-shipping"])
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut paths = vec![fixture.root().join("bin")];
    paths.extend(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    ));
    command.env("PATH", std::env::join_paths(paths).unwrap());
    let mut child = command.spawn().unwrap();
    let started = Instant::now();
    while !fixture.exists(".stub-pid") {
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "specsync never started"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let pid = fixture.read(".stub-pid").trim().to_string();
    assert!(common::alive(&pid));
    let sent = Command::new("kill")
        .args(["-s", "TERM", &child.id().to_string()])
        .status()
        .unwrap();
    assert!(sent.success());
    let status = child.wait().unwrap();
    assert!(!status.success(), "chough ended normally after SIGTERM");
    let started = Instant::now();
    while common::alive(&pid) {
        if started.elapsed() > Duration::from_secs(10) {
            let _ = Command::new("kill").args(["-9", &pid]).status();
            panic!("specsync {pid} kept running after chough was stopped");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// #442: a definition claim adds the basis beside approval_valid. The rest of
/// SpecSync's JSON, including recorded_claims, stays byte for byte. A reply with
/// no definition claim is unchanged.
#[test]
fn status_adds_the_approval_basis_beside_approval_valid() {
    let fixture = fixture();
    let relayed = "{\n  \"summary\": {\n    \"approval_valid\": true,\n    \"state\": \"approved\"\n  },\n  \"recorded_claims\": [\n    {\n      \"gate\": \"definition\",\n      \"name\": \"SYNTHETIC Human\",\n      \"relayed_by\": {\n        \"decided_by\": \"SYNTHETIC Human\",\n        \"recorded_by\": \"agent-t1\",\n        \"where\": \"a test\",\n        \"words\": \"yes\"\n      }\n    }\n  ]\n}\n";
    fixture.write(".stub-out", relayed);
    let output = run_env(&fixture, &["change", "status", "free-shipping"], &[]);
    assert!(output.status.success());
    let text = String::from_utf8(output.stdout).unwrap();
    assert!(text.contains("\"approval_basis\": \"relayed\""), "{text}");
    assert!(
        text.contains("\"approval_relayed_by\": \"agent-t1\""),
        "{text}"
    );
    assert!(text.contains(&relayed[relayed.find("\"recorded_claims\"").unwrap()..]));
    let value: serde_json::Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["summary"]["approval_valid"], true);
    assert_eq!(value["summary"]["approval_basis"], "relayed");
    assert_eq!(value["summary"]["approval_relayed_by"], "agent-t1");

    let direct = "{\n  \"summary\": {\n    \"approval_valid\": true\n  },\n  \"recorded_claims\": [\n    {\"gate\": \"definition\", \"name\": \"SYNTHETIC Human\"}\n  ]\n}\n";
    fixture.write(".stub-out", direct);
    let output = run_env(&fixture, &["change", "status"], &[]);
    assert!(output.status.success());
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["summary"]["approval_basis"], "direct");
    assert!(value["summary"]["approval_relayed_by"].is_null());

    fixture.write(".stub-out", "{\"summary\":{\"approval_valid\":true}}\n");
    let output = run_env(&fixture, &["change", "status"], &[]);
    assert_eq!(output.stdout, b"{\"summary\":{\"approval_valid\":true}}\n");
}

#[test]
fn an_invalid_native_bound_refuses_status_naming_a_valid_retry() {
    let fixture = fixture();
    fixture.write(".stub-out", "{}\n");
    for invalid in ["0", "3601", "soon"] {
        let _ = fs::remove_file(fixture.root().join(".stub-argv"));
        let output = run_env(
            &fixture,
            &["change", "status", "free-shipping"],
            &[("CHOUGH_NATIVE_TIMEOUT_SECONDS", invalid)],
        );
        assert_eq!(output.status.code(), Some(1), "{invalid}");
        assert!(!fixture.exists(".stub-argv"), "{invalid}: specsync ran");
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(
            error.contains("from 1 to 3600")
                && error.contains(
                    "`CHOUGH_NATIVE_TIMEOUT_SECONDS=120 chough change status free-shipping`"
                ),
            "{invalid}: {error}"
        );
    }
    // The retry it names succeeds.
    let output = run_env(
        &fixture,
        &["change", "status", "free-shipping"],
        &[("CHOUGH_NATIVE_TIMEOUT_SECONDS", "120")],
    );
    assert!(output.status.success());
    assert_eq!(
        argv(&fixture),
        ["change", "status", "free-shipping", "--json"]
    );
}

// REQ-cli-059 (#179, DRIVE-20 slice 2): `chough change ship` ships after the review,
// closes the review gate with its relay and moves the session to done.

const SHIP_ID: &str = "a5";
const SHIP_KEY: &str = "ship-a5";
const REVIEW_GATE: &str = "Implementation review of a5";

/// A stand-in for `specsync change ship` and `change status`. Ship records each
/// argument on its own line in `.stub-ship-calls` (appending), publishes its PID in
/// `.stub-pid` whole (renamed into place), sleeps `.stub-ship-sleep` seconds when that
/// file exists, prints `.stub-ship-out` and `.stub-ship-err`, and exits with
/// `.stub-ship-exit` (0 when absent). Review and approve record their call on one line in
/// `.stub-native-calls`, and each argument on its own line in `.stub-native-args`, each
/// call ended by an empty line. Ship, review and approve each add their name to
/// `.stub-steps`, in the order they run. Status reports an archived change, or exits 2
/// while `.stub-status-fail` exists.
const SHIP_STUB: &str = r#"#!/bin/sh
if [ "$2" = ship ] || [ "$2" = review ] || [ "$2" = approve ]; then echo "$2" >>.stub-steps; fi
if [ "$2" = ship ]; then
    for argument in "$@"; do printf '%s\n' "$argument"; done >>.stub-ship-calls
    echo $$ >.stub-pid.tmp && mv .stub-pid.tmp .stub-pid
    if [ -f .stub-ship-sleep ]; then sleep "$(cat .stub-ship-sleep)"; fi
    if [ -f .stub-ship-out ]; then cat .stub-ship-out; fi
    if [ -f .stub-ship-err ]; then cat .stub-ship-err >&2; fi
    exit "$(cat .stub-ship-exit 2>/dev/null || echo 0)"
fi
if [ "$2" = review ] || [ "$2" = approve ]; then
    echo "$*" >>.stub-native-calls
    { for argument in "$@"; do printf '%s\n' "$argument"; done; echo; } >>.stub-native-args
    if [ -f .stub-review-exit ]; then echo 'review refused' >&2; exit "$(cat .stub-review-exit)"; fi
    exit 0
fi
if [ -f .stub-status-fail ]; then echo 'status failed' >&2; exit 2; fi
printf '{"summary":{"id":"%s","state":"archived","approval_valid":true,"correction_valid":true,"terminal_evidence":{"validity":"authenticated-history"}},"acceptance_entries":[{"path":"specs/cli/cli.spec.md","kind":"file"}]}\n' "$3"
"#;

/// A session for native change `a5` at `stage`, its review gate open, with the
/// archive files the move into done reads (as `tests/advance_to.rs` builds them).
fn shipping_session_at(stage: &str) -> Fixture {
    shipping_session(stage, true, &[REVIEW_GATE])
}

/// As [`shipping_session_at`], with or without the native change recorded and with
/// `gates` open.
fn shipping_session(stage: &str, native: bool, gates: &[&str]) -> Fixture {
    let fixture = Fixture::new();
    fixture.write(".specsync/config.toml", "specs_dir = \"specs\"\n");
    fixture.write(".specsync/sdd.json", "{\"enabled\": true}\n");
    fixture.write("bin/specsync", SHIP_STUB);
    fixture.executable("bin/specsync");
    fixture.hi_stand_in();
    let dir = ".specsync/archive/changes/2026-11-01-a5";
    fixture.write(
        &format!("{dir}/finalization.json"),
        &format!(
            "{{\"schema_version\": 2, \"change_id\": \"a5\", \"timestamp\": 500, \"implementation_commit\": \"{}\"}}\n",
            "1".repeat(40)
        ),
    );
    fixture.write(
        &format!("{dir}/verification.json"),
        &serde_json::to_string_pretty(&serde_json::json!({
            "commit": "2".repeat(40),
            "passed": true,
            "requirement_ids": ["REQ-cli-001"],
            "acceptance_manifest": {"schema_version": 1, "entries": [
                {"path": "specs/cli/cli.spec.md", "kind": "file"}
            ]},
        }))
        .unwrap(),
    );
    fixture.write(
        &format!("{dir}/change.md"),
        "---\nid: a5\nstate: archived\n---\n\n# Title of a5\n\n## Intent\n\nx\n\n## Acceptance Criteria\n\n- a5 works\n",
    );
    fixture.ok(&["session", "new", SHIP_KEY, "--objective", "Ship a5"]);
    // The review gate drives the native review as the decided human (REQ-records-008).
    fixture.write(
        ".chough/local/identity.toml",
        "[[human]]\nname = \"SYNTHETIC Human\"\naliases = [\"SYNTHETIC-human\"]\nspecsync_actor = \"SYNTHETIC-reviewer\"\n",
    );
    fixture.ok(&["checkpoint", "--native-change", SHIP_ID]);
    fixture.ok(&[
        "stage",
        "reset",
        "--json",
        "--to",
        stage,
        "--reason",
        "Ready to ship",
    ]);
    for gate in gates {
        fixture.ok(&["checkpoint", "--awaiting-human", gate]);
    }
    if !native {
        // A session that lost its native change record; reaching accept needs one, so
        // the record is cleared after the reset.
        fixture.ok(&["session", "use", SHIP_KEY]);
        fixture.set_front("native_change", "");
    }
    fixture.commit("fixture");
    fixture
}

/// The ship session's checkpoint, open or archived.
fn ship_session(fixture: &Fixture) -> serde_json::Value {
    fixture.session_json(SHIP_KEY)
}

/// The four relay values for the review gate.
fn review_relay() -> Vec<&'static str> {
    vec![
        "--close-gate",
        REVIEW_GATE,
        "--decided-by",
        "SYNTHETIC-human",
        "--words",
        "pass",
        "--where",
        "a test",
        "--recorded-by",
        "SYNTHETIC-agent",
    ]
}

fn ship_with<'a>(id: &'a str, rest: &[&'a str]) -> Vec<&'a str> {
    let mut args = vec!["change", "ship", id];
    args.extend_from_slice(rest);
    args
}

fn ship_calls(fixture: &Fixture) -> Vec<String> {
    if !fixture.exists(".stub-ship-calls") {
        return vec![];
    }
    fixture
        .read(".stub-ship-calls")
        .lines()
        .map(String::from)
        .collect()
}

/// The arguments of each native review or approve call, in order.
fn native_arguments(fixture: &Fixture) -> Vec<Vec<String>> {
    if !fixture.exists(".stub-native-args") {
        return vec![];
    }
    fixture
        .read(".stub-native-args")
        .split_terminator("\n\n")
        .map(|call| call.lines().map(String::from).collect())
        .collect()
}

/// Every file under `.chough/` except the lock directory, with its bytes.
fn records(root: &Path) -> BTreeMap<String, Vec<u8>> {
    dot_chough(root)
        .into_iter()
        .filter(|(name, _)| !name.starts_with(".chough/local"))
        .collect()
}

/// Whether the archived story's Timeline records the review gate closed with the four
/// values. After the move into done there is no open session, so the story is read
/// directly.
fn gate_closed_with_relay(fixture: &Fixture) -> bool {
    let expected = serde_json::json!({
        "decided_by": "SYNTHETIC-human", "words": "pass", "where": "a test",
        "recorded_by": "SYNTHETIC-agent"
    });
    // The session may still be open (a refused done move) or archived.
    let file = if fixture.is_archived(SHIP_KEY) {
        fixture.story_of(SHIP_KEY)
    } else {
        fixture.session_file_of(SHIP_KEY)
    };
    relays(&fixture.read(&file)).iter().any(|relay| {
        let four = serde_json::json!({
            "decided_by": relay["decided_by"], "words": relay["words"],
            "where": relay["where"], "recorded_by": relay["recorded_by"]
        });
        four == expected
    })
}

/// The `relayed_by` of each gate-closed Timeline entry in `story`, in order, read from
/// its labelled lines (REQ-history-002), as JSON.
fn relays(story: &str) -> Vec<serde_json::Value> {
    let mut found = vec![];
    let mut gate_closed = false;
    let mut in_relay = false;
    for line in story.lines() {
        if line.starts_with("- ") {
            gate_closed = line.contains("· gate-closed ·");
            in_relay = false;
        } else if gate_closed && line == "  - relayed_by:" {
            found.push(serde_json::json!({}));
            in_relay = true;
        } else if in_relay && let Some(part) = line.strip_prefix("    - ") {
            let (key, value) = part.split_once(": ").expect("a relay part is `key: value`");
            let value = if value.starts_with('"') {
                serde_json::from_str(value).unwrap()
            } else {
                serde_json::Value::from(value)
            };
            if let Some(relay) = found.last_mut() {
                relay[key] = value;
            }
        } else if line.starts_with("  - ") {
            in_relay = false;
        }
    }
    found
}

#[test]
fn ship_with_the_review_relay_ships_closes_the_gate_and_moves_to_done() {
    let fixture = shipping_session_at("accept");
    fixture.write(".stub-ship-out", "SHIPPED a5\n");
    let output = run_env(&fixture, &ship_with(SHIP_ID, &review_relay()), &[]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(ship_calls(&fixture), ["change", "ship", SHIP_ID]);
    // REQ-records-008: the review ran once, as the decided human, before the ship.
    assert_eq!(
        fixture.read(".stub-native-calls"),
        format!(
            "change review {SHIP_ID} --reviewer=SYNTHETIC-reviewer --verdict=pass --words=pass --where=a test --recorded-by=SYNTHETIC-agent\n"
        )
    );
    assert!(
        output.stdout.starts_with(b"SHIPPED a5\n"),
        "SpecSync's output does not come first: {}",
        String::from_utf8_lossy(&output.stdout)
    );
    assert!(
        gate_closed_with_relay(&fixture),
        "no relayed gate-closed event"
    );
    let session = ship_session(&fixture);
    assert_eq!(session["stage"]["current"], "done", "{session:#}");
    assert_eq!(session["awaiting_human"], serde_json::json!([]));
}

/// #249 (REQ-records-008, REQ-cli-059): the native review `chough change ship` runs as the
/// decided human passed only `--reviewer` and `--verdict`, so SpecSync's review.json named
/// the reviewer with no relay. SpecSync 6.3.0's `change review` takes the relay as
/// `--words`, `--where` and `--recorded-by`: ship runs `specsync change review` once as
/// that human, with the relay's words, place and recording agent as `--words`, `--where`
/// and `--recorded-by`, each one argument, then `specsync change ship`.
#[test]
fn ship_passes_the_relay_to_the_native_review() {
    let fixture = shipping_session_at("accept");
    let words = "Ship it, the review passes";
    let place = "SYNTHETIC chat, 2026-11-13 03:44Z, relayed by SYNTHETIC-coordinator";
    let relay = [
        "--close-gate",
        REVIEW_GATE,
        "--decided-by",
        "SYNTHETIC-human",
        "--words",
        words,
        "--where",
        place,
        "--recorded-by",
        "SYNTHETIC-agent",
    ];
    let output = run_env(&fixture, &ship_with(SHIP_ID, &relay), &[]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        native_arguments(&fixture),
        [vec![
            "change".to_string(),
            "review".to_string(),
            SHIP_ID.to_string(),
            "--reviewer=SYNTHETIC-reviewer".to_string(),
            "--verdict=pass".to_string(),
            format!("--words={words}"),
            format!("--where={place}"),
            "--recorded-by=SYNTHETIC-agent".to_string(),
        ]]
    );
    assert_eq!(fixture.read(".stub-steps"), "review\nship\n");
    assert_eq!(ship_calls(&fixture), ["change", "ship", SHIP_ID]);
}

/// #249 review (REQ-records-008): Chough's relay flags accept a value that starts with
/// `-`, but SpecSync's flags take such a value only joined to the flag. Words, a place and
/// a recording agent that each start with `-` reach the native review as one
/// `--flag=value` argument apiece, so the review runs instead of failing in SpecSync's
/// argument parser.
#[test]
fn ship_passes_a_relay_that_starts_with_a_hyphen_as_one_argument_per_field() {
    let fixture = shipping_session_at("accept");
    let relay = [
        "--close-gate",
        REVIEW_GATE,
        "--decided-by",
        "SYNTHETIC-human",
        "--words=-x, go",
        "--where=-SYNTHETIC chat, 2026-11-14",
        "--recorded-by=-SYNTHETIC-agent",
    ];
    let output = run_env(&fixture, &ship_with(SHIP_ID, &relay), &[]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        native_arguments(&fixture),
        [vec![
            "change".to_string(),
            "review".to_string(),
            SHIP_ID.to_string(),
            "--reviewer=SYNTHETIC-reviewer".to_string(),
            "--verdict=pass".to_string(),
            "--words=-x, go".to_string(),
            "--where=-SYNTHETIC chat, 2026-11-14".to_string(),
            "--recorded-by=-SYNTHETIC-agent".to_string(),
        ]]
    );
    assert_eq!(fixture.read(".stub-steps"), "review\nship\n");
}

/// REQ-cli-059 (0.6.1), TC-cli-change-ship-prints-a-short-summary-and-its-reports-under-json:
/// `chough change ship` prints SpecSync's output, then at most 12 lines of text naming
/// the review, the ship, the gate close and the move into done; `--json` prints every
/// step's full report after SpecSync's output instead, so an agent loses nothing.
#[test]
fn ship_prints_a_short_summary_after_specsync_and_every_report_under_json() {
    let fixture = shipping_session_at("accept");
    fixture.write(".stub-ship-out", "SHIPPED a5\n");
    let output = run_env(&fixture, &ship_with(SHIP_ID, &review_relay()), &[]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let summary = stdout
        .strip_prefix("SHIPPED a5\n")
        .unwrap_or_else(|| panic!("SpecSync's output does not come first: {stdout}"));
    assert!(
        summary.lines().count() <= 12,
        "the summary is over 12 lines: {summary}"
    );
    assert!(!summary.contains('{'), "the summary holds JSON: {summary}");
    for part in [
        "Review: ",
        "specsync change review a5",
        "Ship: specsync change ship a5",
        "Gate: ",
        REVIEW_GATE,
        "Move: accept -> done",
    ] {
        assert!(summary.contains(part), "no {part:?} in {summary}");
    }
    assert_eq!(ship_session(&fixture)["stage"]["current"], "done");

    let fixture = shipping_session_at("accept");
    fixture.write(".stub-ship-out", "SHIPPED a5\n");
    let mut args = ship_with(SHIP_ID, &review_relay());
    args.push("--json");
    let output = run_env(&fixture, &args, &[]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).unwrap();
    let reports = stdout
        .strip_prefix("SHIPPED a5\n")
        .unwrap_or_else(|| panic!("SpecSync's output does not come first: {stdout}"));
    let reports: Vec<serde_json::Value> = serde_json::Deserializer::from_str(reports)
        .into_iter()
        .collect::<Result<_, _>>()
        .unwrap_or_else(|error| panic!("{error}: {reports}"));
    assert_eq!(reports.len(), 2, "{reports:#?}");
    assert_eq!(reports[0]["relayed_decision"]["gate"], REVIEW_GATE);
    assert_eq!(
        reports[0]["checkpoint"]["awaiting_human"],
        serde_json::json!([])
    );
    assert_eq!(reports[1]["applied"]["to"], "done");
    assert_eq!(reports[1]["stage"]["current"], "done");
}

/// REQ-cli-059, REQ-records-008: a review gate's relay naming no configured human is
/// refused before SpecSync runs; a refused review stops the ship with its output and
/// exit code.
#[test]
fn ship_refuses_an_unknown_human_and_stops_on_a_refused_review() {
    let fixture = shipping_session_at("accept");
    let before = records(fixture.root());
    let mut relay = review_relay();
    relay[3] = "nobody";
    let output = run_env(&fixture, &ship_with(SHIP_ID, &relay), &[]);
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("refused:human-identity-unknown"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!fixture.exists(".stub-native-calls"));
    assert!(ship_calls(&fixture).is_empty());
    assert_eq!(records(fixture.root()), before);
    fixture.write(".stub-review-exit", "3");
    let output = run_env(&fixture, &ship_with(SHIP_ID, &review_relay()), &[]);
    assert_eq!(output.status.code(), Some(3));
    assert_eq!(String::from_utf8_lossy(&output.stderr), "review refused\n");
    assert!(
        ship_calls(&fixture).is_empty(),
        "the ship ran after a refused review"
    );
    assert_eq!(records(fixture.root()), before);
}

/// F1 of the second fresh-eyes round (REQ-records-008): a ship that closes a gate
/// driving nothing still names a configured human, refused before SpecSync ships.
#[test]
fn ship_refuses_an_unknown_human_at_a_gate_that_drives_nothing() {
    const NOTES: &str = "Approve the release notes";
    let fixture = shipping_session("accept", true, &[]);
    fixture.ok(&[
        "checkpoint",
        "--awaiting-human",
        NOTES,
        "--holds",
        "accept",
        "--drives",
        "none",
    ]);
    let before = records(fixture.root());
    let mut relay = review_relay();
    relay[1] = NOTES;
    relay[3] = "nobody";
    let output = run_env(&fixture, &ship_with(SHIP_ID, &relay), &[]);
    assert!(!output.status.success(), "the ship took any name");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("refused:human-identity-unknown"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(ship_calls(&fixture).is_empty(), "SpecSync shipped");
    assert!(!fixture.exists(".stub-native-calls"));
    assert_eq!(records(fixture.root()), before);
}

#[test]
fn a_specsync_ship_refusal_passes_through_and_records_nothing() {
    let fixture = shipping_session_at("accept");
    let stdout: &[u8] = b"Ship readiness: blocked\r\n\xff";
    let stderr: &[u8] = b"Error: the scoped review is stale\nrun `specsync change review`";
    fs::write(fixture.root().join(".stub-ship-out"), stdout).unwrap();
    fs::write(fixture.root().join(".stub-ship-err"), stderr).unwrap();
    fixture.write(".stub-ship-exit", "1");
    let before = records(fixture.root());
    let output = run_env(&fixture, &ship_with(SHIP_ID, &review_relay()), &[]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, stdout);
    assert_eq!(output.stderr, stderr);
    assert_eq!(ship_calls(&fixture), ["change", "ship", SHIP_ID]);
    assert_eq!(records(fixture.root()), before, ".chough/ changed");
}

#[test]
fn ship_refuses_before_running_without_the_relay_or_outside_accept() {
    let relay = review_relay();
    let incomplete: Vec<&str> = relay[..8].to_vec();
    let mut wrong_gate = review_relay();
    wrong_gate[1] = "Scope approval of a5";
    let long_words = "w".repeat(5_000);
    let mut too_long = review_relay();
    too_long[5] = &long_words;
    let values_only: Vec<&str> = relay[2..].to_vec();
    let docs_gate = "Docs check of a5";
    let full = format!("chough change ship {SHIP_ID} --close-gate \"{REVIEW_GATE}\"");
    let bare = format!("chough change ship {SHIP_ID}`");
    let close_docs: Vec<&str> = [
        "checkpoint",
        "--close-gate",
        docs_gate,
        "--decided-by",
        "SYNTHETIC-human",
        "--words",
        "fine",
        "--where",
        "a test",
        "--recorded-by",
        "SYNTHETIC-agent",
        // A docs check held at accept drives the review by default, and is not one.
        "--no-native",
    ]
    .to_vec();
    // Each case: the arguments; the stage, whether the native change is recorded and
    // the open gates; the command the refusal must name; the steps that recovery
    // takes; and the ship that then succeeds.
    struct Case<'a> {
        args: Vec<&'a str>,
        stage: &'a str,
        native: bool,
        gates: Vec<&'a str>,
        names: String,
        recover: Vec<Vec<&'a str>>,
        then: Vec<&'a str>,
    }
    let with_relay = ship_with(SHIP_ID, &relay);
    let without_relay = ship_with(SHIP_ID, &[]);
    let review = vec![REVIEW_GATE];
    let cases = vec![
        Case {
            args: without_relay.clone(),
            stage: "accept",
            native: true,
            gates: review.clone(),
            names: full.clone(),
            recover: vec![],
            then: with_relay.clone(),
        },
        Case {
            args: ship_with(SHIP_ID, &incomplete),
            stage: "accept",
            native: true,
            gates: review.clone(),
            names: full.clone(),
            recover: vec![],
            then: with_relay.clone(),
        },
        Case {
            args: ship_with(SHIP_ID, &wrong_gate),
            stage: "accept",
            native: true,
            gates: review.clone(),
            names: full.clone(),
            recover: vec![],
            then: with_relay.clone(),
        },
        Case {
            args: ship_with(SHIP_ID, &too_long),
            stage: "accept",
            native: true,
            gates: review.clone(),
            names: full.clone(),
            recover: vec![],
            then: with_relay.clone(),
        },
        Case {
            args: ship_with(SHIP_ID, &values_only),
            stage: "accept",
            native: true,
            gates: review.clone(),
            names: full.clone(),
            recover: vec![],
            then: with_relay.clone(),
        },
        Case {
            args: ship_with("b6", &relay),
            stage: "accept",
            native: true,
            gates: review.clone(),
            names: format!("chough change ship {SHIP_ID}"),
            recover: vec![],
            then: with_relay.clone(),
        },
        Case {
            args: with_relay.clone(),
            stage: "accept",
            native: false,
            gates: review.clone(),
            names: format!("chough checkpoint --native-change {SHIP_ID}`"),
            recover: vec![vec!["checkpoint", "--native-change", SHIP_ID]],
            then: with_relay.clone(),
        },
        Case {
            args: with_relay.clone(),
            stage: "accept",
            native: true,
            gates: vec![REVIEW_GATE, docs_gate],
            names: format!("chough checkpoint --close-gate \"{docs_gate}\""),
            recover: vec![close_docs.clone()],
            then: with_relay.clone(),
        },
        Case {
            args: without_relay.clone(),
            stage: "test",
            native: true,
            gates: vec![],
            names: "chough stage advance --to accept`".into(),
            recover: vec![vec!["stage", "advance", "--json", "--to", "accept"]],
            then: without_relay.clone(),
        },
        Case {
            args: with_relay.clone(),
            stage: "accept",
            native: true,
            gates: vec![],
            names: bare.clone(),
            recover: vec![],
            then: without_relay.clone(),
        },
        Case {
            args: ship_with(SHIP_ID, &values_only),
            stage: "accept",
            native: true,
            gates: vec![],
            names: bare.clone(),
            recover: vec![],
            then: without_relay.clone(),
        },
    ];
    for case in cases {
        let fixture = shipping_session(case.stage, case.native, &case.gates);
        let before = records(fixture.root());
        let output = run_env(&fixture, &case.args, &[]);
        let error = String::from_utf8_lossy(&output.stderr);
        let label = format!("{:?} at {} with {:?}", case.args, case.stage, case.gates);
        assert_eq!(output.status.code(), Some(1), "{label}: {error}");
        assert!(ship_calls(&fixture).is_empty(), "{label}: SpecSync ran");
        assert_eq!(records(fixture.root()), before, "{label}: .chough/ changed");
        assert!(
            error.contains(&format!("`{}", case.names)),
            "{label}: the refusal does not name `{}`: {error}",
            case.names
        );
        // The recovery it names succeeds, and then so does the ship.
        for step in &case.recover {
            fixture.ok(step);
        }
        let retried = run_env(&fixture, &case.then, &[]);
        assert!(
            retried.status.success(),
            "{label}: the recovery failed: {}",
            String::from_utf8_lossy(&retried.stderr)
        );
        assert_eq!(ship_calls(&fixture), ["change", "ship", SHIP_ID], "{label}");
        assert_eq!(
            ship_session(&fixture)["stage"]["current"],
            "done",
            "{label}"
        );
    }
}

#[test]
fn a_refused_done_move_after_ship_names_the_remaining_step() {
    let fixture = shipping_session_at("accept");
    fixture.write(".stub-status-fail", "");
    let output = run_env(&fixture, &ship_with(SHIP_ID, &review_relay()), &[]);
    let error = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{error}");
    assert_eq!(ship_calls(&fixture), ["change", "ship", SHIP_ID]);
    assert!(error.contains("shipped"), "{error}");
    assert!(
        error.contains("`chough stage advance --to done`"),
        "the refusal names no remaining step: {error}"
    );
    assert!(gate_closed_with_relay(&fixture));
    assert_eq!(ship_session(&fixture)["stage"]["current"], "accept");
    // The step it names succeeds once native status answers.
    fs::remove_file(fixture.root().join(".stub-status-fail")).unwrap();
    fixture.ok(&["stage", "advance", "--json", "--to", "done"]);
    assert_eq!(ship_session(&fixture)["stage"]["current"], "done");
}

#[test]
fn ship_outlives_the_native_read_bound() {
    let fixture = shipping_session_at("accept");
    fixture.write(".stub-ship-sleep", "2");
    let output = run_env(
        &fixture,
        &ship_with(SHIP_ID, &review_relay()),
        &[("CHOUGH_NATIVE_TIMEOUT_SECONDS", "1")],
    );
    assert!(
        output.status.success(),
        "ship was stopped by the read bound: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(ship_session(&fixture)["stage"]["current"], "done");
}

#[test]
fn the_walkthrough_and_closeout_run_chough_change() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    for name in [
        "docs/walkthrough.md",
        "skills/chough-workflow/references/accept.md",
    ] {
        let text = fs::read_to_string(root.join(name)).unwrap();
        for wanted in [
            "chough change check",
            "chough change ship",
            "specsync change review",
        ] {
            assert!(text.contains(wanted), "{name} does not name `{wanted}`");
        }
        for line in text.lines() {
            assert!(
                !line.contains("specsync change new"),
                "{name} still runs specsync change new: {line}"
            );
            assert!(
                !(line.contains("specsync change check") && line.contains("--commit")),
                "{name} still runs specsync change check --commit: {line}"
            );
            for direct in [
                "specsync change ship ",
                "specsync change ship`",
                "specsync change finalize",
            ] {
                assert!(!line.contains(direct), "{name} still runs {direct}: {line}");
            }
        }
    }
    let walkthrough = fs::read_to_string(root.join("docs/walkthrough.md")).unwrap();
    assert!(walkthrough.contains("chough change new"));
}

/// #189 (REQ-cli-057 as modified): `chough change new` passes `--no-spec-change` and
/// its `--rationale` through, and refuses the first without the second before SpecSync
/// runs.
#[test]
fn change_new_passes_no_spec_change_with_its_rationale() {
    let fixture = fixture();
    let output = run_env(
        &fixture,
        &[
            "change",
            "new",
            "Docs only",
            "--spec",
            "cli",
            "--no-spec-change",
            "--rationale",
            "Only the README changes",
        ],
        &[],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        argv(&fixture),
        [
            "change",
            "new",
            "Docs only",
            "--spec",
            "cli",
            "--no-spec-change",
            "--rationale",
            "Only the README changes",
            "--json"
        ]
    );
    // Without a rationale it is refused before SpecSync runs, naming --rationale.
    fs::remove_file(fixture.root().join(".stub-argv")).unwrap();
    let refused = run_env(
        &fixture,
        &["change", "new", "Docs only", "--no-spec-change"],
        &[],
    );
    assert!(!refused.status.success());
    assert!(!fixture.exists(".stub-argv"), "SpecSync ran");
    let error = String::from_utf8_lossy(&refused.stderr);
    assert!(error.contains("--rationale"), "{error}");
    // The command it names succeeds.
    let retried = run_env(
        &fixture,
        &[
            "change",
            "new",
            "Docs only",
            "--no-spec-change",
            "--rationale",
            "Only the README changes",
        ],
        &[],
    );
    assert!(retried.status.success());
}

/// REQ-history-010, REQ-cli-059, TC-cli-a-ship-records-the-review-it-ran (A3-1): when
/// `chough change ship` runs the review as the decided human, the gate's `gate-closed`
/// entry names that SpecSync command as `native` and the actor it ran as as `actor`,
/// as a close that drives the review itself does.
#[test]
fn a_ship_that_runs_the_review_records_it_on_the_gate_closed_relay() {
    let fixture = shipping_session_at("accept");
    fixture.write(".stub-ship-out", "SHIPPED a5\n");
    let output = run_env(&fixture, &ship_with(SHIP_ID, &review_relay()), &[]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let file = if fixture.is_archived(SHIP_KEY) {
        fixture.story_of(SHIP_KEY)
    } else {
        fixture.session_file_of(SHIP_KEY)
    };
    let story = fixture.read(&file);
    let relay = relays(&story).pop().unwrap_or(serde_json::Value::Null);
    assert_eq!(
        relay["native"],
        format!("specsync change review {SHIP_ID}"),
        "{story}"
    );
    assert_eq!(relay["actor"], "SYNTHETIC-reviewer", "{story}");
}

/// REQ-cli-059, TC-cli-a-ship-reports-the-review-it-ran (A3-3 residual): the close
/// report after a ship that ran the review names it in `native_step.ran` with the actor,
/// as a close that runs the review itself reports it, never `ran: null`.
#[test]
fn a_ship_that_runs_the_review_reports_it_in_native_step() {
    let fixture = shipping_session_at("accept");
    fixture.write(".stub-ship-out", "SHIPPED a5\n");
    // The close's report is behind --json (REQ-cli-059).
    let mut args = ship_with(SHIP_ID, &review_relay());
    args.push("--json");
    let output = run_env(&fixture, &args, &[]);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{stdout}");
    assert!(!stdout.contains("\"ran\": null"), "{stdout}");
    assert!(
        stdout.contains(&format!("\"ran\": \"ran specsync change review {SHIP_ID}")),
        "{stdout}"
    );
}

/// REQ-cli-057, REQ-cli-060, TC-cli-an-unknown-change-leaves-no-baseline (A3-2): a
/// `chough change answer` or `check` that SpecSync refuses for a change ID with no
/// workspace under `.specsync/changes/` writes nothing under `.chough/`, not even a
/// direct-write baseline for that ID.
#[test]
fn a_refused_step_for_an_unknown_change_leaves_no_baseline() {
    let fixture = fixture();
    fixture.init();
    fixture.ok(&["checkpoint", "--next-action", "Run the change steps"]);
    fixture.write(".stub-exit", "1");
    for args in [
        vec!["change", "answer", "nosuch-change", "kind", "bug-fix"],
        vec!["change", "check", "nosuch-change"],
    ] {
        let output = run_env(&fixture, &args, &[]);
        assert!(!output.status.success(), "{args:?} was not refused");
    }
    assert!(
        !fixture.exists(".chough/local/native-writes/nosuch-change.json"),
        "a baseline was written for an unknown change"
    );
}

/// REQ-cli-059 (#298), TC-cli-ship-refuses-a-corrupt-history: a commit between the
/// change's base commit and HEAD that holds the shipping change itself both open and archived is a
/// history SpecSync reads as corrupt, so the archive would not authenticate; the ship
/// refuses before it runs SpecSync's review or ship, naming the commit and the change,
/// with every file unchanged.
#[test]
fn ship_refuses_a_history_with_a_change_both_open_and_archived() {
    let fixture = shipping_session_at("accept");
    let head = |fixture: &Fixture| -> String {
        let output = std::process::Command::new("git")
            .current_dir(fixture.root())
            .args(["rev-parse", "HEAD"])
            .output()
            .unwrap();
        String::from_utf8_lossy(&output.stdout).trim().to_string()
    };
    let base = head(&fixture);
    // a5 is in progress on this branch, with its base recorded.
    std::fs::remove_dir_all(
        fixture
            .root()
            .join(".specsync/archive/changes/2026-11-01-a5"),
    )
    .unwrap();
    fixture.write(
        ".specsync/changes/a5/state.json",
        &format!("{{\"id\": \"a5\", \"state\": \"verifying\", \"base_commit\": \"{base}\"}}\n"),
    );
    fixture.commit("a5 in progress");
    // A merge of main kept the branch's copy of change old beside main's archive of it.
    fixture.write(
        ".specsync/archive/changes/2026-11-01-a5/state.json",
        "{\"id\": \"a5\", \"state\": \"archived\"}\n",
    );
    fixture.commit("a merge keeps a5 open beside an archive of a5");
    let duplicated = head(&fixture);
    fixture.write("notes.txt", "later work\n");
    fixture.commit("later work, with both copies still there");
    std::fs::remove_dir_all(
        fixture
            .root()
            .join(".specsync/archive/changes/2026-11-01-a5"),
    )
    .unwrap();
    fixture.commit("drop the archive copy of a5");

    let record = format!(".chough/sessions/{}/session.md", fixture.active_id());
    let before = fixture.read(&record);
    let output = fixture.run(&ship_with(SHIP_ID, &review_relay()));
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!output.status.success(), "the ship ran: {said}");
    assert!(said.contains("refused:corrupt-history"), "{said}");
    assert!(
        said.contains(&format!("commit {} ", &duplicated[..12])),
        "the commit that brought it in is not named: {said}"
    );
    assert!(said.contains("2 commits"), "{said}");
    assert!(said.contains("without those commits"), "{said}");
    assert!(said.contains("`a5`"), "the change is not named: {said}");
    assert_eq!(ship_calls(&fixture), Vec::<String>::new(), "SpecSync ran");
    assert!(native_arguments(&fixture).is_empty(), "a native step ran");
    assert_eq!(fixture.read(&record), before);
}

/// REQ-cli-093 (#584): a corrupt history is still refused in a subdirectory.
#[test]
fn ship_refuses_a_corrupt_history_in_a_subdirectory() {
    common::in_a_subdirectory(ship_refuses_a_history_with_a_change_both_open_and_archived);
}

/// #333 review: SpecSync counts a change kept both ways only by its two `state.json`
/// files, so a leftover `tasks.md` under an archive folder of the shipping change, as a
/// modify/delete conflict can keep, is no corrupt history and the ship runs.
#[test]
fn ship_runs_with_a_leftover_file_of_an_archived_change() {
    let fixture = shipping_session_at("accept");
    let output = std::process::Command::new("git")
        .current_dir(fixture.root())
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    let base = String::from_utf8_lossy(&output.stdout).trim().to_string();
    std::fs::remove_dir_all(
        fixture
            .root()
            .join(".specsync/archive/changes/2026-11-01-a5"),
    )
    .unwrap();
    fixture.write(
        ".specsync/changes/a5/state.json",
        &format!("{{\"id\": \"a5\", \"state\": \"verifying\", \"base_commit\": \"{base}\"}}\n"),
    );
    fixture.commit("a5 in progress");
    // A leftover tasks.md under an archive folder of a5 itself, with no state.json
    // there: a5 stays open only, so this is no second state (#333, #411).
    fixture.write(
        ".specsync/archive/changes/2026-11-01-a5/tasks.md",
        "# Tasks\n\n- [x] Done\n",
    );
    fixture.commit("merge main, keeping a leftover tasks.md of an a5 archive");
    std::fs::remove_dir_all(
        fixture
            .root()
            .join(".specsync/archive/changes/2026-11-01-a5"),
    )
    .unwrap();
    fixture.commit("drop the leftover");

    let output = fixture.run(&ship_with(SHIP_ID, &review_relay()));
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!said.contains("refused:corrupt-history"), "{said}");
    assert!(output.status.success(), "the ship did not run: {said}");
    assert_eq!(ship_calls(&fixture), ["change", "ship", SHIP_ID], "{said}");
}

/// REQ-cli-093 (#584): the ship runs in a project in a subdirectory too, where it
/// always refused as `refused:history-unchecked`.
#[test]
fn ship_runs_in_a_subdirectory() {
    common::in_a_subdirectory(ship_runs_with_a_leftover_file_of_an_archived_change);
}

/// REQ-cli-059 (#411), TC-cli-ship-ignores-another-changes-corrupt-history: a stacked
/// branch merges the default branch after its base pull request was squash-merged, so
/// the merge commit holds the base's change `old` both open and archived. Since
/// SpecSync 6.4.2 that history decides only `old`'s own evidence (spec-sync#1104), so
/// the ship of `a5` is not refused and runs SpecSync's ship.
#[test]
fn ship_runs_when_another_change_was_both_open_and_archived() {
    let fixture = shipping_session_at("accept");
    let base = head_of(&fixture);
    std::fs::remove_dir_all(
        fixture
            .root()
            .join(".specsync/archive/changes/2026-11-01-a5"),
    )
    .unwrap();
    fixture.write(
        ".specsync/changes/a5/state.json",
        &format!("{{\"id\": \"a5\", \"state\": \"verifying\", \"base_commit\": \"{base}\"}}\n"),
    );
    fixture.write(
        ".specsync/changes/old/state.json",
        "{\"id\": \"old\", \"state\": \"verifying\"}\n",
    );
    fixture.commit("a5 stacked on old, both open");
    fixture.write(
        ".specsync/archive/changes/2026-11-01-old/state.json",
        "{\"id\": \"old\", \"state\": \"archived\"}\n",
    );
    fixture.commit("merge main after old was squash-merged, keeping both copies of old");
    std::fs::remove_dir_all(fixture.root().join(".specsync/changes/old")).unwrap();
    fixture.commit("drop the stale open copy of old");

    let output = fixture.run(&ship_with(SHIP_ID, &review_relay()));
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!said.contains("refused:corrupt-history"), "{said}");
    assert!(output.status.success(), "the ship did not run: {said}");
    assert_eq!(ship_calls(&fixture), ["change", "ship", SHIP_ID], "{said}");
}

/// The full commit id of HEAD in `fixture`.
fn head_of(fixture: &Fixture) -> String {
    let output = std::process::Command::new("git")
        .current_dir(fixture.root())
        .args(["rev-parse", "HEAD"])
        .output()
        .unwrap();
    String::from_utf8_lossy(&output.stdout).trim().to_string()
}

/// REQ-cli-059 (#400): the history check covers every commit from the change's base
/// to HEAD, however many: a commit holding the shipping change both open and archived, followed by
/// 1,001 more commits, is still refused, with nothing run. A recorded base commit the
/// repository does not hold is refused as `refused:history-unchecked`, never passed.
#[test]
fn ship_checks_the_whole_history_and_goes_on_without_a_base() {
    let fixture = shipping_session_at("accept");
    let base = head_of(&fixture);
    std::fs::remove_dir_all(
        fixture
            .root()
            .join(".specsync/archive/changes/2026-11-01-a5"),
    )
    .unwrap();
    fixture.write(
        ".specsync/changes/a5/state.json",
        &format!("{{\"id\": \"a5\", \"state\": \"verifying\", \"base_commit\": \"{base}\"}}\n"),
    );
    fixture.commit("a5 in progress");
    fixture.write(
        ".specsync/archive/changes/2026-11-01-a5/state.json",
        "{\"id\": \"a5\", \"state\": \"archived\"}\n",
    );
    fixture.commit("a merge keeps a5 open beside an archive of a5");
    std::fs::remove_dir_all(
        fixture
            .root()
            .join(".specsync/archive/changes/2026-11-01-a5"),
    )
    .unwrap();
    fixture.commit("drop the archive copy of a5");
    empty_commits(&fixture, 1001);
    let record = format!(".chough/sessions/{}/session.md", fixture.active_id());
    let before = fixture.read(&record);
    let output = fixture.run(&ship_with(SHIP_ID, &review_relay()));
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!output.status.success(), "the ship ran: {said}");
    assert!(said.contains("refused:corrupt-history"), "{said}");
    assert_eq!(ship_calls(&fixture), Vec::<String>::new(), "SpecSync ran");
    assert_eq!(fixture.read(&record), before);

    // A complete clone whose recorded base commit is not an object, as after a squash
    // merge removed it: there is no range to read, so the ship says so and goes on.
    let fixture = shipping_session_at("accept");
    fixture.write(
        ".specsync/changes/a5/state.json",
        &format!(
            "{{\"id\": \"a5\", \"state\": \"verifying\", \"base_commit\": \"{}\"}}\n",
            "3".repeat(40)
        ),
    );
    fixture.commit("a5 with a base the squash merge removed");
    let output = fixture.run(&ship_with(SHIP_ID, &review_relay()));
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(output.status.success(), "{stderr}");
    assert!(
        stderr.contains("could not be checked") && stderr.contains("3333333333"),
        "{stderr}"
    );
    assert_eq!(ship_session(&fixture)["stage"]["current"], "done");
}

/// REQ-cli-059 (#400): in a shallow clone that lacks the change's base commit, the ship
/// refuses as `refused:history-unchecked`, naming `git fetch --unshallow`, with nothing
/// run and nothing written.
#[cfg(unix)]
#[test]
fn ship_in_a_shallow_clone_without_the_base_names_fetch_unshallow() {
    let fixture = shipping_session_at("accept");
    let base = head_of(&fixture);
    fixture.write(
        ".specsync/changes/a5/state.json",
        &format!("{{\"id\": \"a5\", \"state\": \"verifying\", \"base_commit\": \"{base}\"}}\n"),
    );
    fixture.commit("a5 in progress");
    fixture.write("notes.txt", "later work\n");
    fixture.commit("later work");
    let clone = tempfile::tempdir().unwrap();
    let shallow = clone.path().join("shallow");
    let cloned = std::process::Command::new("git")
        .args(["clone", "-q", "--depth", "1"])
        .arg(format!("file://{}", fixture.root().display()))
        .arg(&shallow)
        .output()
        .unwrap();
    assert!(
        cloned.status.success(),
        "{}",
        String::from_utf8_lossy(&cloned.stderr)
    );
    // The machine-local files a clone does not carry: the identity and the pointer.
    let local = fixture.root().join(".chough/local");
    std::fs::create_dir_all(shallow.join(".chough/local")).unwrap();
    for entry in std::fs::read_dir(&local).unwrap().flatten() {
        if entry.path().is_file() {
            std::fs::copy(
                entry.path(),
                shallow.join(".chough/local").join(entry.file_name()),
            )
            .unwrap();
        }
    }
    let record = format!(".chough/sessions/{}/session.md", fixture.active_id());
    let before = std::fs::read_to_string(shallow.join(&record)).unwrap();
    let mut paths = vec![shallow.join("bin")];
    paths.extend(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    ));
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_chough"))
        .arg("--root")
        .arg(&shallow)
        .args(ship_with(SHIP_ID, &review_relay()))
        .env("PATH", std::env::join_paths(paths).unwrap())
        .env("CHOUGH_ACTOR", "SYNTHETIC-agent")
        .output()
        .unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(!output.status.success(), "the ship ran: {stderr}");
    assert!(stderr.contains("refused:history-unchecked"), "{stderr}");
    assert!(stderr.contains("git fetch --unshallow"), "{stderr}");
    assert!(!shallow.join(".stub-ship-calls").exists(), "SpecSync ran");
    assert_eq!(
        std::fs::read_to_string(shallow.join(&record)).unwrap(),
        before
    );
}

/// Add `count` empty commits on the current branch in one `git fast-import` run.
fn empty_commits(fixture: &Fixture, count: usize) {
    use std::io::Write as _;
    let branch = {
        let output = std::process::Command::new("git")
            .current_dir(fixture.root())
            .args(["symbolic-ref", "HEAD"])
            .output()
            .unwrap();
        String::from_utf8_lossy(&output.stdout).trim().to_string()
    };
    let mut stream = String::new();
    for n in 0..count {
        let message = format!("later {n}\n");
        stream.push_str(&format!(
            "commit {branch}\ncommitter Test <test@example.invalid> {} +0000\ndata {}\n{message}",
            1_700_000_000 + n,
            message.len()
        ));
        if n == 0 {
            stream.push_str(&format!("from {}\n", head_of(fixture)));
        }
        stream.push('\n');
    }
    let mut child = std::process::Command::new("git")
        .current_dir(fixture.root())
        .args(["fast-import", "--quiet", "--force"])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(stream.as_bytes())
        .unwrap();
    assert!(child.wait().unwrap().success());
}

/// REQ-cli-059 (#369): with the pointer on another session, `chough change ship <id>
/// --session <s>` closes the gate and moves the stage in `<s>`, and the pointer's
/// session file is byte-identical.
#[test]
fn ship_closes_the_gate_and_moves_the_stage_in_the_pinned_session() {
    let fixture = shipping_session_at("accept");
    let shipping = fixture.active_id();
    fixture.ok(&[
        "session",
        "new",
        "SYNTHETIC-elsewhere",
        "--objective",
        "Other work",
    ]);
    let elsewhere = fixture.active_id();
    assert_ne!(elsewhere, shipping);
    fixture.commit("another session holds the pointer");
    let other_file = format!(".chough/sessions/{elsewhere}/session.md");
    let before = fixture.read(&other_file);
    let mut args = vec!["--session", shipping.as_str()];
    args.extend(ship_with(SHIP_ID, &review_relay()));
    let output = fixture.run(&args);
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let shipped = ship_session(&fixture);
    assert_eq!(shipped["stage"]["current"], "done", "{shipped}");
    assert_eq!(fixture.read(&other_file), before);
}

/// REQ-cli-059 (#369, fable-lead's review): an unpinned ship resolves its session once.
/// A `git` on PATH that moves the shared pointer to another session while the history
/// check runs changes nothing: the gate close and the move into done still land in the
/// session the ship started from, and the other session's file is byte-identical.
#[cfg(unix)]
#[test]
fn ship_keeps_the_session_it_started_from_when_the_pointer_moves() {
    let fixture = shipping_session_at("accept");
    let shipping = fixture.active_id();
    // A recorded base commit, so the history check runs Git.
    let base = head_of(&fixture);
    fixture.write(
        ".specsync/changes/a5/state.json",
        &format!("{{\"id\": \"a5\", \"state\": \"verifying\", \"base_commit\": \"{base}\"}}\n"),
    );
    fixture.ok(&[
        "session",
        "new",
        "SYNTHETIC-elsewhere",
        "--objective",
        "Other work",
    ]);
    let elsewhere = fixture.active_id();
    fixture.ok(&["session", "use", &shipping]);
    let git = std::str::from_utf8(
        &std::process::Command::new("sh")
            .args(["-c", "command -v git"])
            .output()
            .unwrap()
            .stdout,
    )
    .unwrap()
    .trim()
    .to_string();
    fixture.write(
        "bin/git",
        &format!(
            "#!/bin/sh\nfor arg in \"$@\"; do\n  if [ \"$arg\" = rev-list ]; then\n    printf '%s\\n' {elsewhere} > \"{}/.chough/local/active-session\"\n  fi\ndone\nexec {git} \"$@\"\n",
            fixture.root().display()
        ),
    );
    fixture.executable("bin/git");
    fixture.commit("two sessions, the pointer on the shipping one");
    let other_file = format!(".chough/sessions/{elsewhere}/session.md");
    let before = fixture.read(&other_file);
    let output = fixture.run(&ship_with(SHIP_ID, &review_relay()));
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fixture.read(".chough/local/active-session").trim(),
        elsewhere,
        "the pointer was not moved during the ship, so the test proves nothing"
    );
    assert_eq!(ship_session(&fixture)["stage"]["current"], "done");
    assert_eq!(fixture.read(&other_file), before);
}

/// REQ-cli-057 (G1, #367): before SpecSync runs, `chough change` refuses an id, kind,
/// spec, path or question argument that holds a credential or a control character,
/// naming the argument and what it holds and showing none of the value, with or
/// without `--redact`, since SpecSync, not Chough, would write or echo it.
#[test]
fn change_commands_refuse_a_leaking_argument_before_specsync_runs() {
    let fixture = fixture();
    let token = concat!("x ghp_", "abcdefghij0123456789", "abcdefghij0123 y");
    let escape = "fix-\u{1b}[31m";
    let cases: Vec<(Vec<&str>, &str, &str)> = vec![
        (
            vec!["change", "new", "SYNTHETIC work", "--path", token],
            "path",
            "ghp_",
        ),
        (
            vec!["change", "new", "SYNTHETIC work", "--spec", token],
            "spec",
            "ghp_",
        ),
        (
            vec!["change", "new", "SYNTHETIC work", "--kind", token],
            "kind",
            "ghp_",
        ),
        (vec!["change", "status", token], "id", "ghp_"),
        (vec!["change", "check", escape], "id", "\u{1b}"),
        (
            vec!["change", "answer", "free-shipping", token, "an answer"],
            "question",
            "ghp_",
        ),
    ];
    for (args, named, hidden) in cases {
        for redact in [false, true] {
            let _ = std::fs::remove_file(fixture.root().join(".stub-argv"));
            let mut args = args.clone();
            if redact {
                args.insert(0, "--redact");
            }
            let output = run_env(&fixture, &args, &[]);
            let said = format!(
                "{}{}",
                String::from_utf8_lossy(&output.stdout),
                String::from_utf8_lossy(&output.stderr)
            );
            assert_eq!(output.status.code(), Some(1), "{args:?}: {said}");
            assert!(said.contains(named), "{args:?}: {said}");
            assert!(!said.contains(hidden), "{args:?} shows the value: {said}");
            assert!(!fixture.exists(".stub-argv"), "{args:?}: SpecSync ran");
        }
    }
}

/// REQ-records-006 (G1, #367): `chough change ship` never echoes an id that holds a
/// credential. The refusals an id can reach before it is checked against the session,
/// `refused:no-native-change` and `refused:other-change`, name it as `<id holding …>`.
#[test]
fn ship_refusals_do_not_echo_a_credential_id() {
    let token = concat!("x ghp_", "abcdefghij0123456789", "abcdefghij0123 y");
    for native in [false, true] {
        let fixture = shipping_session("accept", native, &[REVIEW_GATE]);
        let output = fixture.run(&ship_with(token, &[]));
        let said = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(!output.status.success(), "{said}");
        let refusal = if native {
            "refused:other-change"
        } else {
            "refused:no-native-change"
        };
        assert!(said.contains(refusal), "{said}");
        assert!(!said.contains("ghp_"), "the id is echoed: {said}");
        assert!(said.contains("<id holding"), "{said}");
    }
}

/// REQ-cli-059 (#400, the tester's run of G1): when Git cannot read a commit in the
/// change's history, the ship refuses as `refused:history-unchecked`, naming the
/// command that fetches every object again, with nothing run.
#[cfg(unix)]
#[test]
fn ship_with_an_unreadable_commit_names_fetch_refetch() {
    let fixture = shipping_session_at("accept");
    let base = head_of(&fixture);
    fixture.write(
        ".specsync/changes/a5/state.json",
        &format!("{{\"id\": \"a5\", \"state\": \"verifying\", \"base_commit\": \"{base}\"}}\n"),
    );
    fixture.commit("a5 in progress");
    let lost = head_of(&fixture);
    fixture.write("notes.txt", "later work\n");
    fixture.commit("later work");
    // Lose the middle commit's object, as a damaged or partly fetched repository can.
    let object = fixture
        .root()
        .join(".git/objects")
        .join(&lost[..2])
        .join(&lost[2..]);
    std::fs::remove_file(&object).unwrap();
    let output = fixture.run(&ship_with(SHIP_ID, &review_relay()));
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(!output.status.success(), "the ship ran: {stderr}");
    assert!(stderr.contains("refused:history-unchecked"), "{stderr}");
    // The commit Git cannot read is named, not only the range.
    assert!(stderr.contains(&lost[..12]), "{stderr}");
    // No remote at all in this fixture: the generic form, which names the remote to give.
    assert!(stderr.contains("git remote add <name> <url>"), "{stderr}");
    assert!(stderr.contains("git fetch --refetch -- <name>"), "{stderr}");
    assert_eq!(ship_calls(&fixture), Vec::<String>::new(), "SpecSync ran");
}

/// REQ-cli-059 (#400, fable-lead's read of #413): a recorded base commit that is not a
/// Git object id, such as a hand edit holding a multi-byte character or other text,
/// never panics. There is no range to read, so the ship says so without printing the
/// value and goes on, as for a base commit that is gone.
#[test]
fn ship_with_a_base_commit_that_is_not_an_object_id_goes_on() {
    for base in [
        "abc\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}\u{e9}",
        "SYNTHETIC-not-a-commit",
    ] {
        let fixture = shipping_session_at("accept");
        fixture.write(
            ".specsync/changes/a5/state.json",
            &format!("{{\"id\": \"a5\", \"state\": \"verifying\", \"base_commit\": \"{base}\"}}\n"),
        );
        fixture.commit("a5 with a base_commit that is not an object id");
        let output = fixture.run(&ship_with(SHIP_ID, &review_relay()));
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        assert_ne!(
            output.status.code(),
            Some(101),
            "{base:?} panicked: {stderr}"
        );
        assert!(output.status.success(), "{base:?}: {stderr}");
        assert!(
            stderr.contains("could not be checked"),
            "{base:?}: {stderr}"
        );
        // Byte 12 of the first falls inside a character; no part of either is shown.
        assert!(
            !stderr.contains(&base[..3]),
            "{base:?} printed raw: {stderr}"
        );
        assert_eq!(ship_session(&fixture)["stage"]["current"], "done");
    }
}

/// REQ-cli-059 (#400, the tester's recheck of #413): the refusal for a commit Git
/// cannot read names the remote that holds the history by its real name, so the
/// printed command pastes as it is. With one remote named `upstream`, running what is
/// printed brings the object back and the ship goes on.
#[cfg(unix)]
#[test]
fn the_refetch_command_names_the_real_remote_and_works() {
    for name in ["upstream", "it's", "-x", "a&b"] {
        refetch_with_a_remote_named(name);
    }
}

fn refetch_with_a_remote_named(name: &str) {
    let fixture = shipping_session_at("accept");
    let base = head_of(&fixture);
    fixture.write(
        ".specsync/changes/a5/state.json",
        &format!("{{\"id\": \"a5\", \"state\": \"verifying\", \"base_commit\": \"{base}\"}}\n"),
    );
    fixture.commit("a5 in progress");
    let lost = head_of(&fixture);
    fixture.write("notes.txt", "later work\n");
    fixture.commit("later work");
    let remote = tempfile::tempdir().unwrap();
    let bare = remote.path().join("upstream.git");
    let cloned = std::process::Command::new("git")
        .args(["clone", "-q", "--bare"])
        .arg(fixture.root())
        .arg(&bare)
        .output()
        .unwrap();
    assert!(
        cloned.status.success(),
        "{}",
        String::from_utf8_lossy(&cloned.stderr)
    );
    fixture.git(&["remote", "add", "--", name, &bare.display().to_string()]);
    let object = fixture
        .root()
        .join(".git/objects")
        .join(&lost[..2])
        .join(&lost[2..]);
    std::fs::remove_file(&object).unwrap();
    let output = fixture.run(&ship_with(SHIP_ID, &review_relay()));
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(!output.status.success(), "{name}: the ship ran: {stderr}");
    let line = stderr
        .lines()
        .find(|line| line.contains("git fetch --refetch"))
        .unwrap_or_else(|| panic!("{name}: no refetch command: {stderr}"));
    let command = line.split('`').nth(1).unwrap().to_string();
    // Pasted into a shell exactly as printed.
    let fetched = std::process::Command::new("sh")
        .args(["-c", &command])
        .current_dir(fixture.root())
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .unwrap();
    assert!(
        fetched.status.success(),
        "{name}: `{command}`: {}",
        String::from_utf8_lossy(&fetched.stderr)
    );
    let output = fixture.run(&ship_with(SHIP_ID, &review_relay()));
    assert!(
        output.status.success(),
        "{name}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// REQ-cli-059 (#400, fable-lead's read of #413): with several remotes and none that
/// the branch tracks, the refusal names them, quoted, and says to pick the one that
/// holds the history; it does not say to add a remote. Filling in one name works.
#[cfg(unix)]
#[test]
fn several_untracked_remotes_are_named_to_choose_from() {
    let fixture = shipping_session_at("accept");
    let base = head_of(&fixture);
    fixture.write(
        ".specsync/changes/a5/state.json",
        &format!("{{\"id\": \"a5\", \"state\": \"verifying\", \"base_commit\": \"{base}\"}}\n"),
    );
    fixture.commit("a5 in progress");
    let lost = head_of(&fixture);
    fixture.write("notes.txt", "later work\n");
    fixture.commit("later work");
    let remote = tempfile::tempdir().unwrap();
    let bare = remote.path().join("upstream.git");
    let cloned = std::process::Command::new("git")
        .args(["clone", "-q", "--bare"])
        .arg(fixture.root())
        .arg(&bare)
        .output()
        .unwrap();
    assert!(cloned.status.success());
    for name in ["upstream", "fork"] {
        fixture.git(&["remote", "add", name, &bare.display().to_string()]);
    }
    let object = fixture
        .root()
        .join(".git/objects")
        .join(&lost[..2])
        .join(&lost[2..]);
    std::fs::remove_file(&object).unwrap();
    let output = fixture.run(&ship_with(SHIP_ID, &review_relay()));
    let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(!output.status.success(), "the ship ran: {stderr}");
    assert!(
        stderr.contains("'fork'") && stderr.contains("'upstream'"),
        "{stderr}"
    );
    assert!(!stderr.contains("git remote add"), "{stderr}");
    let line = stderr
        .lines()
        .find(|line| line.contains("git fetch --refetch"))
        .unwrap();
    let command = line
        .split('`')
        .nth(1)
        .unwrap()
        .replace("<remote>", "'upstream'");
    let fetched = std::process::Command::new("sh")
        .args(["-c", &command])
        .current_dir(fixture.root())
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .unwrap();
    assert!(
        fetched.status.success(),
        "`{command}`: {}",
        String::from_utf8_lossy(&fetched.stderr)
    );
    let output = fixture.run(&ship_with(SHIP_ID, &review_relay()));
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// REQ-cli-059 (#400, corvid-agent's review of #413): a change folder whose tree object
/// Git cannot read is not an absent folder. With the `.specsync/changes` tree of the
/// commit that holds the shipping change both open and archived deleted, the ship refuses as
/// `refused:history-unchecked`, naming that commit, with no ship call; the control,
/// with nothing deleted, refuses as `refused:corrupt-history`.
#[cfg(unix)]
#[test]
fn an_unreadable_change_folder_tree_is_never_read_as_absent() {
    for delete in [false, true] {
        let fixture = shipping_session_at("accept");
        let base = head_of(&fixture);
        std::fs::remove_dir_all(
            fixture
                .root()
                .join(".specsync/archive/changes/2026-11-01-a5"),
        )
        .unwrap();
        fixture.write(
            ".specsync/changes/a5/state.json",
            &format!("{{\"id\": \"a5\", \"state\": \"verifying\", \"base_commit\": \"{base}\"}}\n"),
        );
        fixture.commit("a5 in progress");
        fixture.write(
            ".specsync/archive/changes/2026-11-01-a5/state.json",
            "{\"id\": \"a5\", \"state\": \"archived\"}\n",
        );
        // A file only this commit's .specsync/changes holds, so its tree is its own.
        fixture.write(".specsync/changes/a5/tasks.md", "# Tasks\n");
        fixture.commit("a merge keeps a5 open beside an archive of a5");
        let both = head_of(&fixture);
        std::fs::remove_dir_all(
            fixture
                .root()
                .join(".specsync/archive/changes/2026-11-01-a5"),
        )
        .unwrap();
        std::fs::remove_file(fixture.root().join(".specsync/changes/a5/tasks.md")).unwrap();
        fixture.commit("drop the archive copy of a5");
        if delete {
            let tree = std::process::Command::new("git")
                .current_dir(fixture.root())
                .args(["rev-parse", &format!("{both}:.specsync/changes")])
                .output()
                .unwrap();
            let tree = String::from_utf8_lossy(&tree.stdout).trim().to_string();
            std::fs::remove_file(
                fixture
                    .root()
                    .join(".git/objects")
                    .join(&tree[..2])
                    .join(&tree[2..]),
            )
            .unwrap();
        }
        let output = fixture.run(&ship_with(SHIP_ID, &review_relay()));
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(
            !output.status.success(),
            "delete={delete}: the ship ran: {stderr}"
        );
        if delete {
            assert!(stderr.contains("refused:history-unchecked"), "{stderr}");
            assert!(stderr.contains(&both[..12]), "{stderr}");
        } else {
            assert!(stderr.contains("refused:corrupt-history"), "{stderr}");
        }
        assert_eq!(ship_calls(&fixture), Vec::<String>::new(), "SpecSync ran");
    }
}

/// REQ-cli-057 (#412), TC-cli-a-leaking-description-rationale-or-answer-is-refused: a
/// description, a `--rationale` and an answer holding a leak are refused before SpecSync
/// runs, naming the argument and the kind and never the value; under `--redact` SpecSync
/// gets the value redacted and one line says how many were replaced; a control character
/// is refused under `--redact` too.
#[test]
fn a_leaking_description_rationale_or_answer_is_refused_before_specsync_runs() {
    let fixture = fixture();
    let token = concat!("x ghp_", "abcdefghij0123456789", "abcdefghij0123 y");
    let cases: Vec<(Vec<&str>, &str)> = vec![
        (vec!["change", "new", token], "description"),
        (
            vec![
                "change",
                "new",
                "SYNTHETIC work",
                "--no-spec-change",
                "--rationale",
                token,
            ],
            "rationale",
        ),
        (
            vec![
                "change",
                "answer",
                "free-shipping",
                "acceptance_criteria",
                token,
            ],
            "answer",
        ),
    ];
    for (args, named) in cases {
        let _ = fs::remove_file(fixture.root().join(".stub-argv"));
        let output = run_env(&fixture, &args, &[]);
        let said = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(!output.status.success(), "{named}: {said}");
        assert!(
            said.contains("refused:leak") && said.contains(named),
            "{named}: {said}"
        );
        assert!(!said.contains("ghp_"), "{named}: {said}");
        assert!(!fixture.exists(".stub-argv"), "{named}: specsync ran");
        let mut redacting = args.clone();
        redacting.insert(0, "--redact");
        let output = run_env(&fixture, &redacting, &[]);
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(output.status.success(), "{named}: {stderr}");
        let passed = argv(&fixture).join("\n");
        assert!(
            passed.contains("<redacted:") && !passed.contains("ghp_"),
            "{named}: {passed}"
        );
        assert!(stderr.contains("redacted 1"), "{named}: {stderr}");
    }
    let _ = fs::remove_file(fixture.root().join(".stub-argv"));
    let output = run_env(
        &fixture,
        &["--redact", "change", "new", "SYNTHETIC \u{1b}[31m red"],
        &[],
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{stderr}");
    assert!(stderr.contains("refused:control-character"), "{stderr}");
    assert!(!fixture.exists(".stub-argv"), "specsync ran");
}

/// REQ-records-006 (#367, #412), TC-records-a-close-gate-value-is-named-by-what-it-holds:
/// `change ship --close-gate` given a value holding a token and an escape sequence, with
/// and without the rest of the relay, refuses naming what the gate holds, and no output
/// repeats the token or the escape.
#[test]
fn change_ship_names_a_close_gate_value_by_what_it_holds() {
    // No gate open, so the refusal names the gate given, which must not echo.
    let fixture = shipping_session("accept", true, &[]);
    let gate = concat!(
        "x ghp_",
        "abcdefghij0123456789",
        "abcdefghij0123 \u{1b}[31my"
    );
    let relay = [
        "--decided-by",
        "SYNTHETIC-human",
        "--words",
        "ok",
        "--where",
        "chat",
        "--recorded-by",
        "probe",
    ];
    for with_relay in [true, false] {
        let mut args = vec!["change", "ship", SHIP_ID, "--close-gate", gate];
        if with_relay {
            args.extend(relay);
        }
        let output = fixture.run(&args);
        let said = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(!output.status.success(), "{said}");
        assert!(!said.contains("ghp_") && !said.contains('\u{1b}'), "{said}");
        assert!(said.contains("<gate holding"), "{said}");
    }
}

/// REQ-cli-071 (DRIVE-20): `chough change approve` records a relayed human
/// approval of the change definition by running SpecSync's approve with the
/// relay's fields in its note, in order, joined by `; `; `--note` is appended,
/// and the step runs in `--root`.
#[test]
fn approve_runs_specsync_with_the_relay_in_the_note() {
    let fixture = fixture();
    configured_human(&fixture);
    let output = run_env(
        &fixture,
        &[
            "change",
            "approve",
            "free-shipping",
            "--actor",
            "SYNTHETIC-human",
            "--words",
            "Yes, approved.",
            "--where",
            "pi chat SYNTHETIC-session, message 2",
            "--recorded-by",
            "probe t9",
            "--note",
            "quest q-14-1",
        ],
        &[],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        argv(&fixture),
        vec![
            "change",
            "approve",
            "free-shipping",
            "--actor",
            "SYNTHETIC-actor",
            "--note",
            "relayed=yes; decided-by=SYNTHETIC-human; words=Yes, approved.; where=pi chat SYNTHETIC-session, message 2; recorded-by=probe t9; note=quest q-14-1"
        ]
    );
    assert_eq!(
        fixture.read(".stub-cwd").trim_end(),
        canonical(fixture.root()),
        "approve ran outside --root"
    );
}

/// REQ-cli-071: without `--recorded-by`, the note names the running binary, and
/// without `--note` the note holds no `note=` field.
#[test]
fn approve_defaults_the_recorder_to_the_chough_version() {
    let fixture = fixture();
    configured_human(&fixture);
    let output = run_env(
        &fixture,
        &[
            "change",
            "approve",
            "free-shipping",
            "--actor",
            "SYNTHETIC-human",
            "--words",
            "Yes.",
            "--where",
            "pi chat SYNTHETIC-session, message 2",
        ],
        &[],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let argv = argv(&fixture);
    let note = argv.last().unwrap();
    assert_eq!(
        note,
        &format!(
            "relayed=yes; decided-by=SYNTHETIC-human; words=Yes.; where=pi chat SYNTHETIC-session, message 2; recorded-by=chough {}",
            env!("CARGO_PKG_VERSION")
        )
    );
    assert!(!note.contains("note="), "no --note given: {note}");
}

/// REQ-cli-071 (#575): `--via <channel>` sets `relayed=<channel>`, and a blank `--via`
/// refuses as `refused:incomplete-relay` before SpecSync runs.
#[test]
fn approve_records_custom_via_channel_and_refuses_blank_via() {
    let fixture = fixture();
    configured_human(&fixture);
    let output = run_env(
        &fixture,
        &[
            "change",
            "approve",
            "free-shipping",
            "--actor",
            "SYNTHETIC-human",
            "--words",
            "Yes.",
            "--where",
            "claude code session 42, message 3",
            "--via",
            "claude code",
        ],
        &[],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let argv = argv(&fixture);
    let note = argv.last().unwrap();
    assert!(
        note.starts_with("relayed=claude code; decided-by=SYNTHETIC-human;"),
        "expected custom --via channel, got: {note}"
    );

    let blank = run_env(
        &fixture,
        &[
            "change",
            "approve",
            "free-shipping",
            "--actor",
            "SYNTHETIC-human",
            "--words",
            "Yes.",
            "--where",
            "claude code session 42, message 3",
            "--via",
            "   ",
        ],
        &[],
    );
    assert!(!blank.status.success());
    let stderr = String::from_utf8_lossy(&blank.stderr);
    assert!(
        stderr.contains("refused:incomplete-relay") && stderr.contains("--via"),
        "expected blank --via refusal, got: {stderr}"
    );
}

/// REQ-cli-071: an approval without the approver, their words or the citation is
/// not a relay, so a missing or blank relay field, or a present but blank
/// `--recorded-by`, refuses before SpecSync runs, naming the flag and the
/// command to run again.
#[test]
fn approve_refuses_before_running_without_the_relay() {
    let fixture = fixture();
    let full = [
        "change",
        "approve",
        "free-shipping",
        "--actor",
        "SYNTHETIC-human",
        "--words",
        "Yes.",
        "--where",
        "pi chat SYNTHETIC-session, message 2",
    ];
    // Every required flag absent at once, then each one at a time.
    let mut cases: Vec<(Vec<&str>, &str)> = vec![(full[0..3].to_vec(), "--actor")];
    for (position, named) in [(3usize, "--actor"), (5, "--words"), (7, "--where")] {
        let mut args = full.to_vec();
        args.remove(position);
        args.remove(position);
        cases.push((args, named));
    }
    // Each required value blank, and a present but blank recorder.
    for (position, named) in [(4usize, "--actor"), (6, "--words"), (8, "--where")] {
        let mut args = full.to_vec();
        args[position] = "   ";
        cases.push((args, named));
    }
    let mut args = full.to_vec();
    args.extend(["--recorded-by", "  "]);
    cases.push((args, "--recorded-by"));
    for (args, named) in cases {
        let _ = fs::remove_file(fixture.root().join(".stub-argv"));
        let output = run_env(&fixture, &args, &[]);
        let said = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(!output.status.success(), "{named}: {said}");
        assert!(
            said.contains("refused:incomplete-relay") && said.contains(named),
            "{named}: {said}"
        );
        assert!(
            said.contains("chough change approve"),
            "{named} does not name the command to run again: {said}"
        );
        assert!(!fixture.exists(".stub-argv"), "{named}: SpecSync ran");
    }
}

/// #475: one identity rule for both — `chough change approve` refuses an unconfigured
/// `--actor` before SpecSync runs, naming the identity files the way a gate close does,
/// and a configured actor runs the native approval as that human's SpecSync actor while
/// the relay note still records the name given.
#[test]
fn approve_resolves_the_actor_like_a_gate_close_does() {
    let fixture = fixture();
    let relay = [
        "change",
        "approve",
        "free-shipping",
        "--actor",
        "SYNTHETIC-unconfigured",
        "--words",
        "Yes.",
        "--where",
        "pi chat SYNTHETIC-session, message 2",
    ];
    let output = run_env(&fixture, &relay, &[]);
    assert!(
        !output.status.success(),
        "an unconfigured actor was approved"
    );
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.contains("refused:human-identity-unknown"), "{said}");
    assert!(said.contains("identity.toml"), "{said}");
    assert!(said.contains("worktree"), "{said}");
    assert!(
        !fixture.exists(".stub-argv"),
        "SpecSync ran for an unknown actor"
    );

    configured_human(&fixture);
    let relay = [
        "change",
        "approve",
        "free-shipping",
        "--actor",
        "SYNTHETIC-human",
        "--words",
        "Yes.",
        "--where",
        "pi chat SYNTHETIC-session, message 2",
    ];
    let output = run_env(&fixture, &relay, &[]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let passed = argv(&fixture).join("\n");
    assert!(
        passed.contains("--actor\nSYNTHETIC-actor"),
        "the native approval did not run as the SpecSync actor: {passed}"
    );
    assert!(
        passed.contains("decided-by=SYNTHETIC-human"),
        "the relay note lost the name given: {passed}"
    );
}

/// REQ-cli-071: SpecSync's standard output, standard error and exit code pass
/// through unchanged, as for every change step.
#[test]
fn approve_passes_specsync_output_and_exit_code_through() {
    let fixture = fixture();
    configured_human(&fixture);
    // Bytes no text handling would keep as they are: no final newline, a CR, a NUL
    // and invalid UTF-8.
    let stdout: &[u8] = b"{\"summary\":{\"state\":\"approved\"}}\r\nsecond line\0\xff";
    let stderr: &[u8] = b"Error: refused: the definition is not approved yet";
    fs::write(fixture.root().join(".stub-out"), stdout).unwrap();
    fs::write(fixture.root().join(".stub-err"), stderr).unwrap();
    let relay = [
        "change",
        "approve",
        "free-shipping",
        "--actor",
        "SYNTHETIC-human",
        "--words",
        "Yes.",
        "--where",
        "pi chat SYNTHETIC-session, message 2",
    ];
    for code in ["0", "1", "3"] {
        fixture.write(".stub-exit", code);
        let output = run_env(&fixture, &relay, &[]);
        assert_eq!(output.stdout, stdout, "stdout, exit {code}");
        assert_eq!(output.stderr, stderr, "stderr, exit {code}");
        assert_eq!(
            output.status.code(),
            Some(code.parse().unwrap()),
            "exit code {code}"
        );
    }
}

/// REQ-cli-071 (REQ-cli-057, G1, #367, #412): before SpecSync runs, an id holding
/// a credential is refused as `refused:unshowable-argument`, and an actor or relay
/// field holding a control character is refused, with the value never shown, with
/// or without `--redact`; a leak in the actor or a relay field is refused naming
/// the field and the kind, or, under `--redact`, replaced, with the count said on
/// standard error ahead of SpecSync's output.
#[test]
fn approve_refuses_a_leaking_argument_before_specsync_runs() {
    let fixture = fixture();
    configured_human(&fixture);
    let token = concat!("x ghp_", "abcdefghij0123456789", "abcdefghij0123 y");
    let escape = "fix-\u{1b}[31m";
    fn case(extra: &[&'static str]) -> Vec<&'static str> {
        let mut args = vec!["change", "approve", "free-shipping"];
        args.extend_from_slice(extra);
        args
    }
    // Each case: the arguments, the refusal it must reach without `--redact`, and
    // whether `--redact` redacts instead of refusing. An id, checked with
    // `refuse_unshowable`, and a control character are refused either way; a leak in
    // a relay field that SpecSync writes is refused plain and redacted under --redact.
    let cases: Vec<(Vec<&str>, &str, bool)> = vec![
        (
            vec!["change", "approve", token],
            "refused:unshowable-argument",
            false,
        ),
        (
            case(&[
                "--actor",
                token,
                "--words",
                "Yes.",
                "--where",
                "pi chat SYNTHETIC-session, message 2",
            ]),
            "refused:leak",
            true,
        ),
        (
            case(&[
                "--actor",
                "SYNTHETIC-human",
                "--words",
                token,
                "--where",
                "pi chat SYNTHETIC-session, message 2",
            ]),
            "refused:leak",
            true,
        ),
        (
            case(&[
                "--actor",
                "SYNTHETIC-human",
                "--words",
                escape,
                "--where",
                "pi chat SYNTHETIC-session, message 2",
            ]),
            "refused:control-character",
            false,
        ),
    ];
    for (mut args, named, redacts) in cases {
        for redact in [false, true] {
            let _ = fs::remove_file(fixture.root().join(".stub-argv"));
            if redact {
                args.insert(0, "--redact");
            }
            let output = run_env(&fixture, &args, &[]);
            if redact && redacts {
                // The leak is replaced, SpecSync runs, and the count is said first.
                let stderr = String::from_utf8_lossy(&output.stderr);
                assert!(output.status.success(), "{named} --redact: {stderr}");
                let passed = argv(&fixture).join("\n");
                assert!(
                    passed.contains("<redacted:") && !passed.contains("ghp_"),
                    "{named} --redact: {passed}"
                );
                assert!(stderr.contains("redacted 1"), "{named} --redact: {stderr}");
            } else {
                let said = format!(
                    "{}{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
                assert!(!output.status.success(), "{named}: {said}");
                assert!(said.contains(named), "{named}: {said}");
                assert!(
                    !said.contains("ghp_") && !said.contains('\u{1b}'),
                    "{named}: {said}"
                );
                assert!(!fixture.exists(".stub-argv"), "{named}: SpecSync ran");
            }
            if redact {
                args.remove(0);
            }
        }
    }
}

/// REQ-cli-095 (#511, DRIVE-20): `chough change send-back` records a relayed human
/// send-back of an approved change by running SpecSync's send-back with the human's
/// reason and the relay's fields in its reason, in order, joined by `; `; `--note`
/// is appended, and the step runs in `--root`.
#[test]
fn send_back_runs_specsync_with_the_relay_in_the_reason() {
    let fixture = fixture();
    configured_human(&fixture);
    let output = run_env(
        &fixture,
        &[
            "change",
            "send-back",
            "free-shipping",
            "--actor",
            "SYNTHETIC-human",
            "--words",
            "Yes, send it back.",
            "--where",
            "pi chat SYNTHETIC-session, message 2",
            "--reason",
            "The declaration missed one path.",
            "--recorded-by",
            "probe t9",
            "--note",
            "quest q-14-1",
        ],
        &[],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        argv(&fixture),
        vec![
            "change",
            "send-back",
            "free-shipping",
            "--actor",
            "SYNTHETIC-actor",
            "--reason",
            "reason=The declaration missed one path.; relayed=yes; decided-by=SYNTHETIC-human; words=Yes, send it back.; where=pi chat SYNTHETIC-session, message 2; recorded-by=probe t9; note=quest q-14-1"
        ]
    );
    assert_eq!(
        fixture.read(".stub-cwd").trim_end(),
        canonical(fixture.root()),
        "send-back ran outside --root"
    );
}

/// REQ-cli-095: without `--recorded-by`, the reason names the running binary, and
/// without `--note` the reason holds no `note=` field.
#[test]
fn send_back_defaults_the_recorder_to_the_chough_version() {
    let fixture = fixture();
    configured_human(&fixture);
    let output = run_env(
        &fixture,
        &[
            "change",
            "send-back",
            "free-shipping",
            "--actor",
            "SYNTHETIC-human",
            "--words",
            "Yes.",
            "--where",
            "pi chat SYNTHETIC-session, message 2",
            "--reason",
            "The declaration missed one path.",
        ],
        &[],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let argv = argv(&fixture);
    let reason = argv.last().unwrap();
    assert_eq!(
        reason,
        &format!(
            "reason=The declaration missed one path.; relayed=yes; decided-by=SYNTHETIC-human; words=Yes.; where=pi chat SYNTHETIC-session, message 2; recorded-by=chough {}",
            env!("CARGO_PKG_VERSION")
        )
    );
    assert!(!reason.contains("note="), "no --note given: {reason}");
}

/// REQ-cli-095 (#575): `--via <channel>` sets `relayed=<channel>`, and a blank
/// `--via` refuses as `refused:incomplete-relay` before SpecSync runs.
#[test]
fn send_back_records_custom_via_channel_and_refuses_blank_via() {
    let fixture = fixture();
    configured_human(&fixture);
    let output = run_env(
        &fixture,
        &[
            "change",
            "send-back",
            "free-shipping",
            "--actor",
            "SYNTHETIC-human",
            "--words",
            "Yes.",
            "--where",
            "claude code session 42, message 3",
            "--reason",
            "The declaration missed one path.",
            "--via",
            "claude code",
        ],
        &[],
    );
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let argv = argv(&fixture);
    let reason = argv.last().unwrap();
    assert!(
        reason.contains("; relayed=claude code; decided-by=SYNTHETIC-human;"),
        "expected custom --via channel, got: {reason}"
    );

    let blank = run_env(
        &fixture,
        &[
            "change",
            "send-back",
            "free-shipping",
            "--actor",
            "SYNTHETIC-human",
            "--words",
            "Yes.",
            "--where",
            "claude code session 42, message 3",
            "--reason",
            "The declaration missed one path.",
            "--via",
            "   ",
        ],
        &[],
    );
    assert!(!blank.status.success());
    let stderr = String::from_utf8_lossy(&blank.stderr);
    assert!(
        stderr.contains("refused:incomplete-relay") && stderr.contains("--via"),
        "expected blank --via refusal, got: {stderr}"
    );
}

/// REQ-cli-095: a send-back without the human, their words, the citation or the
/// reason is not a relay, so a missing or blank relay field, or a present but blank
/// `--recorded-by`, refuses before SpecSync runs, naming the flag and the command
/// to run again.
#[test]
fn send_back_refuses_before_running_without_the_relay() {
    let fixture = fixture();
    let full = [
        "change",
        "send-back",
        "free-shipping",
        "--actor",
        "SYNTHETIC-human",
        "--words",
        "Yes.",
        "--where",
        "pi chat SYNTHETIC-session, message 2",
        "--reason",
        "The declaration missed one path.",
    ];
    // Every required flag absent at once, then each one at a time.
    let mut cases: Vec<(Vec<&str>, &str)> = vec![(full[0..3].to_vec(), "--actor")];
    for (position, named) in [
        (3usize, "--actor"),
        (5, "--words"),
        (7, "--where"),
        (9, "--reason"),
    ] {
        let mut args = full.to_vec();
        args.remove(position);
        args.remove(position);
        cases.push((args, named));
    }
    // Each required value blank, and a present but blank recorder.
    for (position, named) in [
        (4usize, "--actor"),
        (6, "--words"),
        (8, "--where"),
        (10, "--reason"),
    ] {
        let mut args = full.to_vec();
        args[position] = "   ";
        cases.push((args, named));
    }
    let mut args = full.to_vec();
    args.extend(["--recorded-by", "  "]);
    cases.push((args, "--recorded-by"));
    for (args, named) in cases {
        let _ = fs::remove_file(fixture.root().join(".stub-argv"));
        let output = run_env(&fixture, &args, &[]);
        let said = format!(
            "{}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(!output.status.success(), "{named}: {said}");
        assert!(
            said.contains("refused:incomplete-relay") && said.contains(named),
            "{named}: {said}"
        );
        assert!(
            said.contains("chough change send-back"),
            "{named} does not name the command to run again: {said}"
        );
        assert!(!fixture.exists(".stub-argv"), "{named}: SpecSync ran");
    }
}

/// #475: one identity rule for both — `chough change send-back` refuses an
/// unconfigured `--actor` before SpecSync runs, naming the identity files the way a
/// gate close does, and a configured actor runs the native send-back as that human's
/// SpecSync actor while the relay reason still records the name given.
#[test]
fn send_back_resolves_the_actor_like_a_gate_close_does() {
    let fixture = fixture();
    let relay = [
        "change",
        "send-back",
        "free-shipping",
        "--actor",
        "SYNTHETIC-unconfigured",
        "--words",
        "Yes.",
        "--where",
        "pi chat SYNTHETIC-session, message 2",
        "--reason",
        "The declaration missed one path.",
    ];
    let output = run_env(&fixture, &relay, &[]);
    assert!(
        !output.status.success(),
        "an unconfigured actor sent the change back"
    );
    let said = String::from_utf8_lossy(&output.stderr);
    assert!(said.contains("refused:human-identity-unknown"), "{said}");
    assert!(said.contains("identity.toml"), "{said}");
    assert!(said.contains("worktree"), "{said}");
    assert!(
        !fixture.exists(".stub-argv"),
        "SpecSync ran for an unknown actor"
    );

    configured_human(&fixture);
    let relay = [
        "change",
        "send-back",
        "free-shipping",
        "--actor",
        "SYNTHETIC-human",
        "--words",
        "Yes.",
        "--where",
        "pi chat SYNTHETIC-session, message 2",
        "--reason",
        "The declaration missed one path.",
    ];
    let output = run_env(&fixture, &relay, &[]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let passed = argv(&fixture).join("\n");
    assert!(
        passed.contains("--actor\nSYNTHETIC-actor"),
        "the native send-back did not run as the SpecSync actor: {passed}"
    );
    assert!(
        passed.contains("decided-by=SYNTHETIC-human"),
        "the relay reason lost the name given: {passed}"
    );
}

/// REQ-cli-095: SpecSync's standard output, standard error and exit code pass
/// through unchanged, as for every change step.
#[test]
fn send_back_passes_specsync_output_and_exit_code_through() {
    let fixture = fixture();
    configured_human(&fixture);
    // Bytes no text handling would keep as they are: no final newline, a CR, a NUL
    // and invalid UTF-8.
    let stdout: &[u8] = b"{\"summary\":{\"state\":\"draft\"}}\r\nsecond line\0\xff";
    let stderr: &[u8] = b"Error: refused: the change is not approved yet";
    fs::write(fixture.root().join(".stub-out"), stdout).unwrap();
    fs::write(fixture.root().join(".stub-err"), stderr).unwrap();
    let relay = [
        "change",
        "send-back",
        "free-shipping",
        "--actor",
        "SYNTHETIC-human",
        "--words",
        "Yes.",
        "--where",
        "pi chat SYNTHETIC-session, message 2",
        "--reason",
        "The declaration missed one path.",
    ];
    for code in ["0", "1", "3"] {
        fixture.write(".stub-exit", code);
        let output = run_env(&fixture, &relay, &[]);
        assert_eq!(output.stdout, stdout, "stdout, exit {code}");
        assert_eq!(output.stderr, stderr, "stderr, exit {code}");
        assert_eq!(
            output.status.code(),
            Some(code.parse().unwrap()),
            "exit code {code}"
        );
    }
}

/// REQ-cli-095 (REQ-cli-057, G1, #367, #412): before SpecSync runs, an id holding
/// a credential is refused as `refused:unshowable-argument`, and an actor or relay
/// field holding a control character is refused, with the value never shown, with
/// or without `--redact`; a leak in the actor or a relay field that SpecSync writes
/// is refused naming the field and the kind, or, under `--redact`, replaced, with
/// the count said on standard error ahead of SpecSync's output.
#[test]
fn send_back_refuses_a_leaking_argument_before_specsync_runs() {
    let fixture = fixture();
    configured_human(&fixture);
    let token = concat!("x ghp_", "abcdefghij0123456789", "abcdefghij0123 y");
    let escape = "fix-\u{1b}[31m";
    fn case(extra: &[&'static str]) -> Vec<&'static str> {
        let mut args = vec!["change", "send-back", "free-shipping"];
        args.extend_from_slice(extra);
        args
    }
    // Each case: the arguments, the refusal it must reach without `--redact`, and
    // whether `--redact` redacts instead of refusing. An id, checked with
    // `refuse_unshowable`, and a control character are refused either way; a leak in
    // a relay field that SpecSync writes is refused plain and redacted under
    // --redact.
    let cases: Vec<(Vec<&str>, &str, bool)> = vec![
        (
            vec!["change", "send-back", token],
            "refused:unshowable-argument",
            false,
        ),
        (
            case(&[
                "--actor",
                token,
                "--words",
                "Yes.",
                "--where",
                "pi chat SYNTHETIC-session, message 2",
                "--reason",
                "The declaration missed one path.",
            ]),
            "refused:leak",
            true,
        ),
        (
            case(&[
                "--actor",
                "SYNTHETIC-human",
                "--words",
                token,
                "--where",
                "pi chat SYNTHETIC-session, message 2",
                "--reason",
                "The declaration missed one path.",
            ]),
            "refused:leak",
            true,
        ),
        (
            case(&[
                "--actor",
                "SYNTHETIC-human",
                "--words",
                "Yes.",
                "--where",
                "pi chat SYNTHETIC-session, message 2",
                "--reason",
                token,
            ]),
            "refused:leak",
            true,
        ),
        (
            case(&[
                "--actor",
                "SYNTHETIC-human",
                "--words",
                escape,
                "--where",
                "pi chat SYNTHETIC-session, message 2",
                "--reason",
                "The declaration missed one path.",
            ]),
            "refused:control-character",
            false,
        ),
    ];
    for (mut args, named, redacts) in cases {
        for redact in [false, true] {
            let _ = fs::remove_file(fixture.root().join(".stub-argv"));
            if redact {
                args.insert(0, "--redact");
            }
            let output = run_env(&fixture, &args, &[]);
            if redact && redacts {
                // The leak is replaced, SpecSync runs, and the count is said first.
                let stderr = String::from_utf8_lossy(&output.stderr);
                assert!(output.status.success(), "{named} --redact: {stderr}");
                let passed = argv(&fixture).join("\n");
                assert!(
                    passed.contains("<redacted:") && !passed.contains("ghp_"),
                    "{named} --redact: {passed}"
                );
                assert!(stderr.contains("redacted 1"), "{named} --redact: {stderr}");
            } else {
                let said = format!(
                    "{}{}",
                    String::from_utf8_lossy(&output.stdout),
                    String::from_utf8_lossy(&output.stderr)
                );
                assert!(!output.status.success(), "{named}: {said}");
                assert!(said.contains(named), "{named}: {said}");
                assert!(
                    !said.contains("ghp_") && !said.contains('\u{1b}'),
                    "{named}: {said}"
                );
                assert!(!fixture.exists(".stub-argv"), "{named}: SpecSync ran");
            }
            if redact {
                args.remove(0);
            }
        }
    }
}

/// A project with the shared SpecSync stub reporting `state` for `lag-change`, the
/// change recorded on the session.
fn lagging(state: &str) -> Fixture {
    let fixture = Fixture::new();
    fixture.stubs();
    fixture.native(state);
    fixture.init();
    fixture.ok(&["checkpoint", "--native-change", "lag-change"]);
    fixture
}

/// REQ-cli-081 (#506), TC-cli-stage-lag-in-next: an approved change with the session at
/// intent shows a `Stage lag:` line naming the state, the stage and the advance to
/// build, and `stage_lag` in JSON; at plan it shows none. Reporting it writes nothing.
#[test]
fn next_names_a_session_behind_its_native_change() {
    let fixture = lagging("approved");
    let file = fixture.session_file();
    let before = fixture.read(&file);
    let next = fixture.ok(&["next", "--json"]);
    let lag = &next["stage_lag"];
    assert_eq!(lag["native_state"], "approved", "{next:#}");
    assert_eq!(lag["stage"], "intent");
    assert_eq!(lag["advance_to"], "build");
    let text = String::from_utf8_lossy(&fixture.run(&["next"]).stdout).to_string();
    assert!(
        text.contains("Stage lag: native change lag-change is approved, but the session is still at intent: run `chough stage advance --to build`."),
        "{text}"
    );
    assert_eq!(fixture.read(&file), before);
    fixture.ok(&[
        "stage",
        "reset",
        "--json",
        "--to",
        "plan",
        "--reason",
        "Caught up",
    ]);
    assert!(fixture.ok(&["next", "--json"])["stage_lag"].is_null());
}

/// REQ-cli-081 (#506), TC-cli-stage-lag-after-check: with a verifying change and a gate
/// opened at intent, a passing `chough change check` prints the lag on standard error,
/// naming the advance to accept and the gate's `--move-gate`; stdout stays SpecSync's.
#[test]
fn change_check_names_the_lag_and_the_gate_to_move() {
    let fixture = lagging("verifying");
    fixture.ok(&["checkpoint", "--awaiting-human", "Implementation review"]);
    let output = fixture.run(&["change", "check", "lag-change", "--no-commit"]);
    assert!(output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Stage lag: native change lag-change is verifying, but the session is still at intent: run `chough stage advance --to accept`."),
        "{stderr}"
    );
    assert!(
        stderr
            .contains("`chough checkpoint --move-gate \"Implementation review\" --holds <stage>`"),
        "{stderr}"
    );
    assert!(!String::from_utf8_lossy(&output.stdout).contains("Stage lag"));
}

/// #526: `chough change check` runs the materialize commit, which carries every tracked
/// edit in the tree, so it must refuse before SpecSync runs when unrelated uncommitted
/// files sit in the working tree: name them, give the command, and write or commit
/// nothing. The issue reproduces a dirtied README.md; an untracked file counts too.
#[test]
fn change_check_refuses_unrelated_uncommitted_files_before_specsync_runs() {
    let fixture = fixture();
    fixture.write(
        ".specsync/changes/fix-526/state.json",
        "{\"affected_paths\":[\"src/input.txt\"],\"affected_specs\":[\"cli\"]}\n",
    );
    fixture.write("README.md", "readme\n");
    fixture.commit("the change's source");
    // An unrelated tracked edit and an unrelated untracked file, neither declared.
    fs::write(fixture.root().join("README.md"), "readme\ndirty\n").unwrap();
    fixture.write("scratch.txt", "scratch\n");

    for args in [
        vec!["change", "check", "fix-526"],
        vec!["change", "check", "fix-526", "--no-commit"],
    ] {
        let output = run_env(&fixture, &args, &[]);
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        assert_eq!(output.status.code(), Some(1), "{args:?}: {stderr}");
        assert!(stderr.contains("refused:unrelated-uncommitted"), "{stderr}");
        assert!(stderr.contains("README.md"), "{stderr}");
        assert!(stderr.contains("scratch.txt"), "{stderr}");
        assert!(stderr.contains("git stash push -u -- <files>"), "{stderr}");
        assert!(stderr.contains("chough change check fix-526"), "{stderr}");
        // SpecSync never ran: no stub artifact and no direct-write baseline, and the
        // tree is exactly as the agent left it.
        assert!(!fixture.exists(".stub-argv"), "{args:?} ran SpecSync");
        assert!(
            !fixture.exists(".chough/local/native-writes/fix-526.json"),
            "{args:?} wrote a baseline on the refusal"
        );
    }
    assert_eq!(
        fs::read_to_string(fixture.root().join("README.md")).unwrap(),
        "readme\ndirty\n"
    );
    assert!(fixture.exists("scratch.txt"));
}

/// REQ-cli-093 (#584): in a project in a subdirectory, `chough change check` takes the
/// change's own files and Chough's records as its own, names a project file from the
/// project, and still refuses for an uncommitted file elsewhere in the repository, which
/// the materialize commit would carry, naming it by a path that works from the project.
#[test]
fn change_check_reads_its_own_files_in_a_subdirectory() {
    common::in_a_subdirectory(|| {
        let fixture = fixture();
        fixture.write(
            ".specsync/changes/fix-584/state.json",
            "{\"affected_paths\":[\"src/input.txt\"],\"affected_specs\":[\"cli\"]}\n",
        );
        fixture.write("README.md", "readme\n");
        fixture.write("../elsewhere.txt", "outside the project\n");
        fixture.git(&["init"]);
        fixture.git(&["add", ".."]);
        fixture.commit("the change's source");

        fixture.write("src/input.txt", "the change's own edit\n");
        fixture.write("specs/cli/requirements.md", "### REQ-cli-001\nEdited.\n");
        fixture.write(".chough/sessions/2026-12-22-fix/session.md", "record\n");
        let check = ["change", "check", "fix-584", "--no-commit"];
        let output = run_env(&fixture, &check, &[]);
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(
            !stderr.contains("refused:unrelated-uncommitted"),
            "{stderr}"
        );
        assert!(
            fixture.exists(".stub-argv"),
            "SpecSync did not run: {stderr}"
        );

        fs::remove_file(fixture.root().join(".stub-argv")).unwrap();
        fixture.write("README.md", "an unrelated edit\n");
        fixture.write("../elsewhere.txt", "an edit outside the project\n");
        let output = run_env(&fixture, &check, &[]);
        let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
        assert!(stderr.contains("refused:unrelated-uncommitted"), "{stderr}");
        assert!(stderr.contains("\n  README.md"), "{stderr}");
        assert!(stderr.contains("\n  ../elsewhere.txt"), "{stderr}");
        assert!(!stderr.contains("src/input.txt"), "{stderr}");
        assert!(!fixture.exists(".stub-argv"), "SpecSync ran");
    });
}

/// #526: the refusal never blocks the change's own work: when only the change's declared
/// paths, Chough's records, its own SpecSync workspace and the specs it materializes are
/// uncommitted, the check runs SpecSync exactly as before.
#[test]
fn change_check_runs_specsync_when_only_the_change_s_own_files_are_uncommitted() {
    let fixture = fixture();
    let state =
        "{\"affected_paths\":[\"src/input.txt\",\"tests/\"],\"affected_specs\":[\"cli\"]}\n";
    fixture.write(".specsync/changes/fix-526/state.json", state);
    fixture.write(
        "specs/cli/requirements.md",
        "### REQ-cli-001\nPreserve files.\n",
    );
    fixture.commit("the change's source");
    // Only the change's own files: a declared edit, a declared new test, the change's
    // workspace, Chough's records and the materialized spec text.
    fs::write(
        fixture.root().join("src/input.txt"),
        "first version\nedited\n",
    )
    .unwrap();
    fixture.write("tests/new_test.rs", "#[test]\nfn t() {}\n");
    fixture.write(
        ".specsync/changes/fix-526/state.json",
        "{\"affected_paths\":[\"src/input.txt\",\"tests/\"],\"affected_specs\":[\"cli\"],\"state\":\"implementing\"}\n",
    );
    fixture.write(
        ".chough/sessions/2026-12-19-fix-526/session.md",
        "# session\n",
    );
    fs::write(
        fixture.root().join("specs/cli/requirements.md"),
        "### REQ-cli-001\nPreserve files.\n\n### REQ-cli-085\nRefuse.\n",
    )
    .unwrap();

    let output = run_env(&fixture, &["change", "check", "fix-526"], &[]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(argv(&fixture), ["change", "check", "fix-526", "--commit"]);
}

/// A `specsync change check` stand-in that reproduces #528: it writes the
/// materialized requirement text - ending in the blank line at EOF the
/// repository's pre-commit hook refuses - the history fragment and the
/// change's records, stages them all, and tries the materialize commit. The
/// hook refuses it, so the stand-in reports SpecSync's error and exits 1 with
/// the half-written state left staged: exactly what Chough must undo.
const REFUSED_CHECK_STUB: &str = r#"#!/bin/sh
id="$3"
printf 'materialized requirement text\n\n' >>specs/cli/requirements.md
mkdir -p specs/cli/history
printf '# %s history\n' "$id" >specs/cli/history/"$id".md
printf '{"state":"verifying","canonical_applied":true}\n' >.specsync/changes/"$id"/state.json
printf '{"verified":true}\n' >.specsync/changes/"$id"/verification.json
printf '[{"attempt":1,"result":"refused"}]\n' >.specsync/changes/"$id"/verification-attempts.json
git add -A
if ! git -c user.name=Test -c user.email=test@example.invalid -c commit.gpgsign=false commit -m "chore(lifecycle): materialize $id"; then
  printf 'error: git commit -m chore(lifecycle): materialize %s failed\n' "$id" >&2
  exit 1
fi
exit 0
"#;

/// A fixture at #528's reproduce point: a Git repository with a change at
/// draft, its requirement text committed, and a pre-commit hook that refuses
/// the materialize commit's blank line at EOF.
fn refused_check_fixture() -> Fixture {
    let fixture = Fixture::new();
    fixture.write("bin/specsync", REFUSED_CHECK_STUB);
    fixture.executable("bin/specsync");

    fixture.write(
        ".specsync/changes/demo-1/state.json",
        "{\"state\":\"draft\",\"canonical_applied\":false}\n",
    );
    fixture.write(".specsync/changes/demo-1/change.md", "# Demo 1\n");
    fixture.commit("baseline");
    // The hook goes in after the init: writing under `.git/` first would make
    // the fixture skip `git init`.
    fixture.write(
        ".git/hooks/pre-commit",
        "#!/bin/sh\nexec git diff --cached --check\n",
    );
    fixture.executable(".git/hooks/pre-commit");
    fixture
}

/// `git <args>` in the fixture, returning its standard output.
fn git_stdout(fixture: &Fixture, args: &[&str]) -> String {
    let output = std::process::Command::new("git")
        .current_dir(fixture.root())
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).unwrap()
}

/// The fixture's `git status --porcelain` output: the tree and the index.
fn porcelain(fixture: &Fixture) -> String {
    git_stdout(fixture, &["status", "--porcelain", "-uall"])
}

/// #528: a check whose materialize commit is refused leaves the tree and the
/// index exactly as they were - the half-written spec, history fragment and
/// records unstaged and reverted, and the change's state.json back to its
/// pre-check bytes - so the change stays retryable, and the note names the
/// cause's source and the command to run again.
#[test]
fn a_refused_materialize_commit_restores_the_tree_and_the_index() {
    let fixture = refused_check_fixture();
    let state_before = fixture.read(".specsync/changes/demo-1/state.json");
    let requirements_before = fixture.read("specs/cli/requirements.md");
    assert!(!state_before.contains("verifying"));

    let output = run_env(&fixture, &["change", "check", "demo-1"], &[]);

    assert_eq!(output.status.code(), Some(1), "the refusal passes through");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("new blank line at EOF"),
        "SpecSync's cause passes through: {stderr}"
    );
    assert!(
        stderr.contains("restored the tree and the index"),
        "the note says what Chough did: {stderr}"
    );
    assert!(
        stderr.contains("chough change check demo-1"),
        "the note names the command to run again: {stderr}"
    );
    assert_eq!(
        porcelain(&fixture),
        "",
        "the tree and the index are exactly as before"
    );
    assert_eq!(
        fixture.read(".specsync/changes/demo-1/state.json"),
        state_before,
        "state.json is back to its pre-check bytes"
    );
    assert_eq!(
        fixture.read("specs/cli/requirements.md"),
        requirements_before,
        "the materialized requirement text is reverted"
    );
    assert!(
        !fixture.exists("specs/cli/history/demo-1.md"),
        "the history fragment is gone"
    );
    assert!(
        !fixture.exists(".specsync/changes/demo-1/verification.json"),
        "the verification record is gone"
    );
    assert!(
        !fixture.exists(".specsync/changes/demo-1/verification-attempts.json"),
        "the attempt log is gone"
    );
}

/// #528: the restore puts the agent's own uncommitted work back exactly - its
/// dirty bytes, not HEAD's - and leaves the index as it was, with the edit
/// unstaged and the scratch file untracked.
#[test]
fn a_refused_check_keeps_the_agents_own_uncommitted_work() {
    let fixture = refused_check_fixture();
    fixture.write(
        "specs/cli/requirements.md",
        "### REQ-cli-001\nPreserve files.\nThe agent's own line.\n",
    );
    fixture.write("notes/scratch.txt", "draft notes\n");
    let dirty_before = porcelain(&fixture);
    assert!(dirty_before.contains(" M specs/cli/requirements.md"));
    assert!(dirty_before.contains("?? notes/scratch.txt"));
    let requirements_before = fixture.read("specs/cli/requirements.md");

    let output = run_env(&fixture, &["change", "check", "demo-1"], &[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        porcelain(&fixture),
        dirty_before,
        "the same dirt, unstaged and untracked as before"
    );
    assert_eq!(
        fixture.read("specs/cli/requirements.md"),
        requirements_before,
        "the agent's bytes, not HEAD's and not the stub's"
    );
    assert_eq!(fixture.read("notes/scratch.txt"), "draft notes\n");
}

/// #528: a check that commits successfully is left alone: the materialize
/// commit stands, the tree is clean, and no restore note is printed.
#[test]
fn a_committed_check_is_left_alone() {
    let fixture = refused_check_fixture();
    // Without the refusing hook, the same stub commits successfully.
    std::fs::remove_file(fixture.root().join(".git/hooks/pre-commit")).unwrap();

    let output = run_env(&fixture, &["change", "check", "demo-1"], &[]);

    assert_eq!(output.status.code(), Some(0));
    assert_eq!(porcelain(&fixture), "", "the materialize commit stands");
    assert!(
        git_stdout(&fixture, &["log", "--oneline", "--grep=materialize demo-1"])
            .contains("materialize demo-1")
    );
    assert!(
        fixture
            .read(".specsync/changes/demo-1/state.json")
            .contains("verifying")
    );
    assert!(
        !String::from_utf8_lossy(&output.stderr).contains("restored the tree"),
        "a success prints no restore note"
    );
}

/// #528: a check that fails before SpecSync writes anything passes through
/// exactly as it always did, with no restore note and nothing touched.
#[test]
fn a_failed_check_that_wrote_nothing_passes_through_untouched() {
    let fixture = Fixture::new();
    fixture.write(
        "bin/specsync",
        "#!/bin/sh\necho 'Error: change demo-1 not found' >&2\nexit 1\n",
    );
    fixture.executable("bin/specsync");
    fixture.commit("baseline");

    let output = run_env(&fixture, &["change", "check", "demo-1"], &[]);

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stderr, b"Error: change demo-1 not found\n");
    assert_eq!(porcelain(&fixture), "");
}

/// #528 outside Git: with no repository there is nothing to restore, and the
/// refusal passes through as it always did.
#[test]
fn a_refused_check_outside_git_passes_through() {
    let fixture = Fixture::new();
    fixture.write("bin/specsync", REFUSED_CHECK_STUB);
    fixture.executable("bin/specsync");

    let output = run_env(&fixture, &["change", "check", "demo-1"], &[]);

    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("materialize demo-1 failed"),
        "the refusal passes through: {stderr}"
    );
    assert!(
        !stderr.contains("restored the tree"),
        "no restore is claimed outside Git"
    );
}

/// #528 review: a dirty symlink is restored as the link the agent left - its
/// target back - never as a plain file written through it. The stand-in plays
/// the tool that follows the link: it replaces the link with a regular file
/// before staging everything and refusing the commit.
#[test]
fn a_refused_check_restores_a_dirty_symlink_as_a_symlink() {
    let fixture = refused_check_fixture();
    fixture.write("links/target.txt", "target content\n");
    std::os::unix::fs::symlink("target.txt", fixture.root().join("links/link.txt")).unwrap();
    fixture.git(&["add", "links"]);
    fixture.commit("the symlink");
    // The agent re-points the link at a new target and keeps that target.
    std::fs::remove_file(fixture.root().join("links/link.txt")).unwrap();
    std::os::unix::fs::symlink("elsewhere.txt", fixture.root().join("links/link.txt")).unwrap();
    fixture.write("links/elsewhere.txt", "elsewhere content\n");
    // The stand-in follows the link - a regular file where the agent left a
    // link - then writes the materialized text, stages and fails the commit.
    fixture.write(
        "bin/specsync",
        "#!/bin/sh\nrm links/link.txt\nprintf 'clobbered through the link\\n' >links/link.txt\nprintf 'materialized requirement text\\n\\n' >>specs/cli/requirements.md\ngit add -A\nif ! git -c user.name=Test -c user.email=test@example.invalid -c commit.gpgsign=false commit -m 'materialize demo-1'; then\n  printf 'error: commit failed\\n' >&2\n  exit 1\nfi\nexit 0\n",
    );
    fixture.executable("bin/specsync");
    let dirty_before = porcelain(&fixture);
    assert!(dirty_before.contains(" M links/link.txt"));
    assert!(dirty_before.contains("?? links/elsewhere.txt"));

    let output = run_env(&fixture, &["change", "check", "demo-1"], &[]);

    assert_eq!(output.status.code(), Some(1));
    let target = std::fs::read_link(fixture.root().join("links/link.txt"))
        .expect("the path is a symlink again, not a plain file");
    assert_eq!(
        target,
        std::path::Path::new("elsewhere.txt"),
        "the agent's link points back at the target it left"
    );
    assert_eq!(
        fixture.read("links/elsewhere.txt"),
        "elsewhere content\n",
        "the link's target is untouched"
    );
    assert_eq!(
        fixture.read("links/target.txt"),
        "target content\n",
        "the old target is untouched"
    );
    assert_eq!(
        porcelain(&fixture),
        dirty_before,
        "the same dirt as before: the link still points where the agent left it"
    );
}

/// #528 review: inside a repository whose state cannot be read - a corrupt
/// index makes `git status` fail - the refusal is never silent: the note says
/// the check passed through unprotected and why.
#[test]
fn a_refused_check_when_the_repository_state_cannot_be_read_says_it_is_unprotected() {
    let fixture = refused_check_fixture();
    // A corrupt index: `git status` fails, while the repository is still
    // inside Git, so the capture cannot proceed and nothing is restored.
    std::fs::write(
        fixture.root().join(".git/index"),
        b"garbage-garbage-garbage",
    )
    .unwrap();

    let output = run_env(&fixture, &["change", "check", "demo-1"], &[]);

    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("passes through unprotected"),
        "the refusal is never silent: {stderr}"
    );
    assert!(
        stderr.contains("git status"),
        "the note names the cause: {stderr}"
    );
    assert!(
        stderr.contains("chough change check demo-1"),
        "the note names the command to run again: {stderr}"
    );
}

/// #528 review: inside a repository whose status output is not valid UTF-8 -
/// one non-UTF-8 dirty filename - the capture cannot proceed, and the refusal
/// is never silent: the note says the check passed through unprotected and
/// why. macOS rejects non-UTF-8 filenames at open(), so this runs on Linux.
/// The dirty file lives under `.chough/`: #526's unrelated-uncommitted refusal
/// exempts Chough's records area, so at the repository root the same file
/// would be refused as unrelated before the capture ever ran.
#[cfg(target_os = "linux")]
#[test]
fn a_refused_check_in_a_repository_with_a_non_utf8_path_says_it_is_unprotected() {
    use std::os::unix::ffi::OsStrExt;
    let fixture = refused_check_fixture();
    // One dirty file whose name is not valid UTF-8, under Chough's records
    // area, which #526 exempts from its unrelated-uncommitted refusal: the
    // check proceeds to #528's capture, which fails on the status bytes.
    let records = fixture.root().join(".chough/tmp");
    std::fs::create_dir_all(&records).unwrap();
    let dirty = records.join(std::ffi::OsStr::from_bytes(b"\xff\xfe-not-utf8.txt"));
    std::fs::write(&dirty, "dirty\n").unwrap();

    let output = run_env(&fixture, &["change", "check", "demo-1"], &[]);

    assert_eq!(output.status.code(), Some(1));
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("passes through unprotected"),
        "the refusal is never silent: {stderr}"
    );
    assert!(
        stderr.contains("not valid UTF-8"),
        "the note names the cause: {stderr}"
    );
    assert!(
        stderr.contains("chough change check demo-1"),
        "the note names the command to run again: {stderr}"
    );
    // The capture could not proceed, so nothing was restored: the refused
    // check leaves the agent's dirty file untouched.
    assert_eq!(
        std::fs::read(&dirty).ok(),
        Some(b"dirty\n".to_vec()),
        "the unprotected refusal leaves the dirty file alone: {stderr}"
    );
}

/// #528 t270 low-4: a dirty file that could not be read at capture time - no
/// read permission, a transient I/O error - is left alone by the restore
/// instead of being destroyed as "deleted before the step". Skipped when the
/// test runs as root, for whom mode 000 still reads.
#[test]
fn a_refused_check_leaves_an_unreadable_file_alone() {
    use std::os::unix::fs::PermissionsExt;
    let fixture = refused_check_fixture();
    fixture.write("notes/unreadable.txt", "the agent's file\n");
    let file = fixture.root().join("notes/unreadable.txt");
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
    if std::fs::read(&file).is_ok() {
        // Root reads through mode 000; the case cannot be staged here.
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
        return;
    }
    let dirty_before = porcelain(&fixture);
    assert!(dirty_before.contains("?? notes/unreadable.txt"));

    let output = run_env(&fixture, &["change", "check", "demo-1"], &[]);

    assert_eq!(output.status.code(), Some(1));
    assert!(
        file.symlink_metadata().is_ok(),
        "the unreadable file survives the refused check"
    );
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644)).unwrap();
    assert_eq!(
        fixture.read("notes/unreadable.txt"),
        "the agent's file\n",
        "its bytes are untouched"
    );
    assert_eq!(
        porcelain(&fixture),
        dirty_before,
        "the same dirt as before: the file is still untracked"
    );
}
