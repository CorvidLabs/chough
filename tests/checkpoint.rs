//! `chough checkpoint` field setters that have no other home.

mod common;

use common::Fixture;

/// REQ-cli-007 (#282, #353), TC-cli-checkpoint-pr-sets-the-pull-request: `checkpoint --pr`
/// sets the session's pull request, a number or an `http(s)` URL, which another process
/// reads back, written as a double-quoted string; `#12` is stored as `12`; an empty value
/// removes `pr`. Any other value is refused naming the two forms, never the value, with
/// the session file byte-identical; a line break is a control character
/// (REQ-records-016); a URL holding a token is refused, or redacted under `--redact`.
/// Like `--objective` and `--title` it adds no Timeline entry.
#[test]
fn checkpoint_pr_sets_and_clears_the_pull_request() {
    let fixture = Fixture::new();
    fixture.configure_human();
    fixture.init();
    let file = fixture.session_file();
    let timeline = |text: &str| text.split_once("## Timeline").unwrap().1.to_string();
    // The session's `pr` front matter line, as written.
    let pr_line = || {
        fixture
            .read(&file)
            .lines()
            .find(|line| line.starts_with("pr:"))
            .map(str::to_string)
    };
    let before = fixture.read(&file);

    fixture.ok(&["checkpoint", "--pr", "150"]);
    assert_eq!(pr_line().as_deref(), Some("pr: \"150\""));
    assert_eq!(fixture.session()["pr"], "150");
    assert_eq!(
        timeline(&fixture.read(&file)),
        timeline(&before),
        "--pr added a Timeline entry"
    );

    let url = "https://github.com/CorvidLabs/jackdaw/pull/150";
    fixture.ok(&["checkpoint", "--pr", url]);
    assert_eq!(pr_line(), Some(format!("pr: \"{url}\"")));
    fixture.ok(&["checkpoint", "--pr", "#12"]);
    assert_eq!(pr_line().as_deref(), Some("pr: \"12\""));

    let set = fixture.read(&file);
    for value in [
        "0",
        "#0",
        "012",
        "src/pr.txt",
        "not a pr",
        "ftp://x/1",
        "42](javascript:alert(1))",
        "https://x/1)[click](javascript:alert(1)",
        concat!("/Users/", "someone", "/notes/pr.txt"),
    ] {
        let refused = fixture.fails(&["checkpoint", "--pr", value]);
        assert!(
            refused.contains("a pull request number") && refused.contains("URL"),
            "{value:?}: {refused}"
        );
        assert!(!refused.contains(value), "{value:?} was echoed: {refused}");
        assert_eq!(fixture.read(&file), set, "--pr {value:?} changed the file");
    }
    let refused = fixture.fails(&["checkpoint", "--pr", "150\n151"]);
    assert!(
        refused.contains("refused:control-character") && refused.contains("U+000A"),
        "{refused}"
    );
    assert_eq!(fixture.read(&file), set, "a refused --pr changed the file");
    let token = concat!(
        "https://github.com/CorvidLabs/jackdaw/pull/150?token=",
        "ghp_",
        "abcdefghijklmnopqrstuvwxyz0123456789"
    );
    let leaked = fixture.fails(&["checkpoint", "--pr", token]);
    assert!(leaked.contains("refused:leak"), "{leaked}");
    assert_eq!(fixture.read(&file), set, "a refused --pr changed the file");
    fixture.ok(&["--redact", "checkpoint", "--pr", token]);
    assert!(
        pr_line().is_some_and(|line| line.contains("<redacted:") && !line.contains("ghp_")),
        "{:?}",
        pr_line()
    );

    fixture.ok(&["checkpoint", "--pr", ""]);
    assert_eq!(pr_line(), None, "--pr \"\" left a pr line");
    assert!(fixture.session()["pr"].is_null() || fixture.session()["pr"] == "");
}

/// REQ-cli-007 (#353), TC-cli-the-pull-request-shows-in-every-view: with `pr` set,
/// `chough next`, `chough status`, `chough context` and `chough checkpoint` each show
/// it, in text and JSON; a session holding `pr: ""`, as many existing ones do, shows no
/// pull request in any of them.
#[test]
fn the_pull_request_shows_in_next_status_context_and_the_checkpoint_view() {
    let fixture = Fixture::new();
    fixture.configure_human();
    fixture.init();
    let views: [&[&str]; 6] = [
        &["next"],
        &["next", "--json"],
        &["status"],
        &["context"],
        &["context", "--json"],
        &["checkpoint"],
    ];
    // A session as many existing ones are, holding `pr: ""`.
    fixture.set_front("pr", "\"\"");
    for view in views {
        let shown = fixture.ok_text(view);
        assert!(
            !shown.contains("PR:"),
            "{view:?} shows an empty PR: {shown}"
        );
        assert!(
            !shown.contains("\"pr\": \"\"") && !shown.contains("\"pr\":\"\""),
            "{view:?} shows an empty pr: {shown}"
        );
    }
    let url = "https://github.com/CorvidLabs/jackdaw/pull/4817";
    fixture.ok(&["checkpoint", "--pr", url]);
    for view in views {
        let shown = fixture.ok_text(view);
        assert!(
            shown.contains(url),
            "{view:?} does not show the PR: {shown}"
        );
    }
    let next = fixture.ok_text(&["next"]);
    assert!(
        next.lines().any(|line| line == format!("PR: {url}")),
        "{next}"
    );
}

/// The active session's `pr` front matter line, as written.
fn pr_line_of(fixture: &Fixture, file: &str) -> Option<String> {
    fixture
        .read(file)
        .lines()
        .find(|line| line.starts_with("pr:"))
        .map(str::to_string)
}

/// REQ-cli-007 (#353), TC-cli-every-session-writer-keeps-the-pull-request-form: every
/// writer of a session file keeps the pull request double-quoted, and keeps `pr` out once
/// `--pr ""` cleared it, not only `checkpoint --pr`: a checkpoint update, a gate opened
/// and cleared, stage moves, an inbox fold, `session new` and `session use`, `doctor
/// --fix`, `session shelve` and the story `session close` writes; a session that never
/// set one keeps its `pr: ""`, as many existing ones do, which reads as none.
#[test]
fn every_session_writer_keeps_the_pull_request_quoted_and_a_cleared_one_out() {
    let fixture = Fixture::new();
    fixture.configure_human();
    fixture.init();
    fixture.commit("fixture");
    let first = fixture.active_id();
    let file = fixture.session_file();
    // A session as many existing ones are keeps its empty value, which reads as none.
    fixture.set_front("pr", "\"\"");
    fixture.ok(&["checkpoint", "--decision", "SYNTHETIC first decision"]);
    assert_eq!(pr_line_of(&fixture, &file).as_deref(), Some("pr: \"\""));
    assert!(fixture.checkpoint().get("pr").is_none());

    fixture.ok(&["checkpoint", "--pr", "42"]);
    let writers: Vec<Vec<&str>> = vec![
        vec!["checkpoint", "--decision", "SYNTHETIC decision"],
        vec!["checkpoint", "--awaiting-human", "SYNTHETIC gate"],
        vec!["checkpoint", "--clear-awaiting-human"],
        vec!["stage", "advance", "--json"],
        vec![
            "stage",
            "back",
            "--to",
            "intent",
            "--reason",
            "SYNTHETIC back",
        ],
        vec![
            "inbox",
            "add",
            "--session",
            &first,
            "--from",
            "SYNTHETIC-agent",
            "--kind",
            "question",
            "--text",
            "SYNTHETIC question",
        ],
        vec!["inbox", "fold"],
        vec!["session", "new", "other", "--objective", "SYNTHETIC other"],
        vec!["session", "use", &first],
        vec!["doctor", "--fix"],
    ];
    let run = |writer: &[&str]| {
        let output = fixture.run(writer);
        assert!(
            output.status.success(),
            "{writer:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    };
    for writer in &writers {
        run(writer);
        assert_eq!(
            pr_line_of(&fixture, &file).as_deref(),
            Some("pr: \"42\""),
            "{writer:?} changed the pr form"
        );
    }
    fixture.ok(&["checkpoint", "--pr", ""]);
    for writer in &writers[..4] {
        run(writer);
        assert_eq!(
            pr_line_of(&fixture, &file),
            None,
            "{writer:?} wrote the cleared pr back"
        );
    }

    // Shelving moves the file as it is; the story a close writes keeps the form.
    fixture.ok(&[
        "checkpoint",
        "--pr",
        "https://github.com/CorvidLabs/jackdaw/pull/42",
    ]);
    let other = fixture.id_of("other");
    fixture.ok(&["session", "use", &other]);
    fixture.ok(&["checkpoint", "--pr", "7"]);
    fixture.ok(&["session", "shelve", &other]);
    let shelved = format!(".chough/archive/shelved/{other}/session.md");
    assert_eq!(pr_line_of(&fixture, &shelved).as_deref(), Some("pr: \"7\""));
    fixture.ok(&["session", "use", &first]);
    fixture.ok(&["session", "close", &first, "--reason", "SYNTHETIC closed"]);
    let story = format!(".chough/archive/sessions/{first}.md");
    assert_eq!(
        pr_line_of(&fixture, &story).as_deref(),
        Some("pr: \"https://github.com/CorvidLabs/jackdaw/pull/42\"")
    );
}

/// REQ-records-016 (#366), TC-records-reserved-words-are-written-quoted: a front matter
/// value a YAML reader takes as other than text, `null`, `~`, `true`, `false`, `yes`,
/// `no`, `on` or `off` in any letter case, is written double-quoted and reads back as
/// text: an objective, a `--no-native-change` reason and a blocker; a decision `true` or
/// `yes` reads back as text; a word that is none of them stays plain.
#[test]
fn yaml_reserved_words_are_written_quoted_and_read_back_as_text() {
    let fixture = Fixture::new();
    fixture.configure_human();
    fixture.init();
    let file = fixture.session_file();
    let front_line = |key: &str| {
        fixture
            .read(&file)
            .lines()
            .find(|line| line.starts_with(&format!("{key}:")))
            .map(str::to_string)
            .unwrap_or_default()
    };
    for word in [
        "null", "Null", "NULL", "~", "true", "True", "TRUE", "false", "False", "yes", "Yes", "YES",
        "no", "No", "on", "On", "ON", "off", "Off", "OFF",
    ] {
        fixture.ok(&["checkpoint", "--objective", word]);
        assert_eq!(front_line("objective"), format!("objective: \"{word}\""));
        assert_eq!(fixture.checkpoint()["objective"], word);
    }
    fixture.ok(&["checkpoint", "--objective", "maybe"]);
    assert_eq!(front_line("objective"), "objective: maybe");

    fixture.ok(&["checkpoint", "--no-native-change", "null"]);
    assert_eq!(front_line("no_native_change"), "no_native_change: \"null\"");
    assert_eq!(fixture.checkpoint()["no_native_change"], "null");
    fixture.ok(&["checkpoint", "--blocker", "Off"]);
    assert!(
        front_line("blockers").contains("\"Off\""),
        "{}",
        front_line("blockers")
    );
    assert!(
        fixture.checkpoint()["blockers"]
            .as_array()
            .unwrap()
            .iter()
            .any(|blocker| blocker == "Off")
    );
    fixture.ok(&["checkpoint", "--decision", "true"]);
    fixture.ok(&["checkpoint", "--decision", "yes"]);
    let decisions = fixture.checkpoint()["decisions"].clone();
    for word in ["true", "yes"] {
        assert!(
            decisions
                .as_array()
                .unwrap()
                .iter()
                .any(|decision| decision == word),
            "{decisions}"
        );
    }
}

/// REQ-records-016, TC-records-flags-stay-booleans: the two flags Chough writes as YAML
/// booleans, an inbox entry's `recorded` and a validation run's `validation_run`, stay
/// plain, and an inbox entry written by 0.6.1 with `recorded: true`, or quoted by a hand
/// edit as `recorded: "true"`, both still read.
#[test]
fn flags_stay_booleans_and_either_form_still_reads() {
    let fixture = Fixture::new();
    fixture.configure_human();
    fixture.init();
    let session = fixture.active_id();
    for (name, recorded) in [
        ("2026-11-19-plain-flag", "true"),
        ("2026-11-19-quoted-flag", "\"true\""),
    ] {
        fixture.write(
            &format!(".chough/sessions/{session}/agent/inbox/{name}.md"),
            &format!(
                "---\nkind: question\nid: {name}\nsession: {session}\nfrom: SYNTHETIC-agent\nvalue: SYNTHETIC {name}\nrecorded: {recorded}\nadded: 2026-11-19T00:00:00Z\n---\nSYNTHETIC {name}\n"
            ),
        );
    }
    let listed = fixture.ok(&["inbox", "list"]).to_string();
    for name in ["2026-11-19-plain-flag", "2026-11-19-quoted-flag"] {
        assert!(listed.contains(name), "{name} did not read: {listed}");
    }
    fixture.ok(&["inbox", "fold"]);
    let questions = fixture.checkpoint()["open_questions"].to_string();
    for name in ["2026-11-19-plain-flag", "2026-11-19-quoted-flag"] {
        assert!(
            questions.contains(name),
            "{name} was not folded: {questions}"
        );
    }
}

/// #508: `chough checkpoint --clear-awaiting-human` withdraws open gates without a human
/// decision, so each `gate-closed` Timeline entry carries ` (withdrawn)` on its line and
/// a `  - withdrawn: ...` field, and records no `relayed_by`.
#[test]
fn clear_awaiting_human_marks_gate_closed_entries_withdrawn() {
    let fixture = Fixture::new();
    fixture.configure_human();
    fixture.init();
    let file = fixture.session_file();
    fixture.ok(&[
        "checkpoint",
        "--awaiting-human",
        "Approve scope of alpha",
        "--awaiting-human",
        "Confirm rollout window",
    ]);
    fixture.ok(&["checkpoint", "--clear-awaiting-human"]);

    let text = fixture.read(&file);
    let closed_lines: Vec<String> = common::timeline(&text)
        .into_iter()
        .filter(|line| line.contains(" · gate-closed · "))
        .collect();
    assert_eq!(closed_lines.len(), 2, "{text}");
    for (line, gate) in closed_lines
        .iter()
        .zip(["Approve scope of alpha", "Confirm rollout window"])
    {
        assert!(
            line.contains(&format!("{gate} (withdrawn)")),
            "gate-closed line is not marked withdrawn: {line}\n{text}"
        );
    }
    assert_eq!(
        text.matches("  - withdrawn: cleared with --clear-awaiting-human")
            .count(),
        2,
        "expected withdrawn field on both gate-closed entries:\n{text}"
    );
    assert!(
        !text.contains("relayed_by"),
        "withdrawn gates must not record relayed_by:\n{text}"
    );

    let history = fixture.ok(&["history", "show"]);
    let closed_records: Vec<&serde_json::Value> = history["entries"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|entry| entry["kind"] == "gate-closed")
        .collect();
    assert_eq!(closed_records.len(), 2, "{history:#}");
    for (record, gate) in closed_records
        .iter()
        .zip(["Approve scope of alpha", "Confirm rollout window"])
    {
        assert_eq!(record["reason"], gate, "{record:#}");
        assert_eq!(
            record["withdrawn"], "cleared with --clear-awaiting-human",
            "{record:#}"
        );
        assert!(
            record["relayed_by"].is_null(),
            "withdrawn gate must not record relayed_by: {record:#}"
        );
    }
}

/// Regression for issue 506, TC-cli-gate-move-rehomes-an-open-gate: a gate opened at
/// intent holds intent and drives none, so it refuses the advance; `--move-gate` moves it
/// to accept, where it drives review, without closing it. It stays listed, the Timeline
/// gains one `gate-moved` entry and no `gate-closed`, and the advance out of intent is
/// no longer refused by it (REQ-cli-030, REQ-history-002).
#[cfg(unix)]
#[test]
fn move_gate_rehomes_an_open_gate_without_closing_it() {
    let fixture = Fixture::new();
    // #506 re-homes a gate in a SpecSync project, where a gate at accept drives review
    // by default; without SpecSync it drives none (#388).
    fixture.stubs();
    fixture.native("approved");
    fixture.init();
    let gate = "Implementation review by a human";
    fixture.ok(&["checkpoint", "--awaiting-human", gate]);
    assert_eq!(
        fixture.ok(&["next", "--json"])["gates"],
        serde_json::json!([{"gate": gate, "holds": "intent", "drives": "none"}])
    );
    let refused = fixture.fails(&["stage", "advance", "--to", "accept", "--reason", "repro"]);
    assert!(refused.contains("refused:awaiting-human"), "{refused}");
    assert!(refused.contains("--move-gate"), "{refused}");
    let before = common::timeline(&fixture.read(&fixture.session_file())).len();

    fixture.ok(&["checkpoint", "--move-gate", gate, "--holds", "accept"]);

    let next = fixture.ok(&["next", "--json"]);
    assert_eq!(
        next["gates"],
        serde_json::json!([{"gate": gate, "holds": "accept", "drives": "review"}])
    );
    assert_eq!(
        fixture.checkpoint()["awaiting_human"],
        serde_json::json!([gate])
    );
    let text = fixture.read(&fixture.session_file());
    let entries = common::timeline(&text);
    assert_eq!(entries.len(), before + 1, "{text}");
    let moved = entries.last().unwrap();
    assert!(
        moved.contains(" · gate-moved · intent → intent · "),
        "{moved}"
    );
    assert!(
        !entries.iter().any(|entry| entry.contains("gate-closed")),
        "{text}"
    );
    assert!(text.contains("- holds: accept"), "{text}");
    assert!(text.contains("- drives: review"), "{text}");
    // The move recorded no decision.
    assert_eq!(fixture.checkpoint()["decisions"], serde_json::json!([]));

    // Out of intent the moved gate no longer refuses; it holds accept.
    fixture.ok(&["stage", "advance", "--json"]);
    assert_eq!(fixture.checkpoint()["stage"]["current"], "design");
    // Timing pairs nothing for the move and counts no unrecognised kind.
    let timing = fixture.ok(&["timing", "--json"]);
    let gates = timing["gates"].as_array().unwrap();
    assert_eq!(gates.len(), 1, "{timing:#}");
    assert_eq!(gates[0]["state"], "open", "{timing:#}");
    assert!(
        !timing.to_string().contains("unrecognised kind"),
        "{timing:#}"
    );
}

/// TC-cli-gate-move-refusals: `--move-gate` for a gate that is not open, with a stage that
/// is not one, or to where the gate already is, is refused with the session file
/// byte-identical; it needs `--holds` and does not combine with the other gate flags.
#[cfg(unix)]
#[test]
fn move_gate_refuses_what_it_cannot_move() {
    let fixture = Fixture::new();
    // #506 re-homes a gate in a SpecSync project, where a gate at accept drives review
    // by default; without SpecSync it drives none (#388).
    fixture.stubs();
    fixture.native("approved");
    fixture.init();
    fixture.ok(&[
        "checkpoint",
        "--awaiting-human",
        "Review",
        "--holds",
        "accept",
    ]);
    let file = fixture.session_file();
    let before = fixture.read(&file);
    let refused = fixture.fails(&["checkpoint", "--move-gate", "Nope", "--holds", "accept"]);
    assert!(refused.contains("refused:gate-not-open"), "{refused}");
    assert!(refused.contains("chough gate list"), "{refused}");
    let refused = fixture.fails(&["checkpoint", "--move-gate", "Review", "--holds", "later"]);
    assert!(refused.contains("--holds must name a stage"), "{refused}");
    let refused = fixture.fails(&["checkpoint", "--move-gate", "Review", "--holds", "accept"]);
    assert!(refused.contains("refused:gate-not-moved"), "{refused}");
    fixture.fails(&["checkpoint", "--move-gate", "Review"]);
    fixture.fails(&[
        "checkpoint",
        "--move-gate",
        "Review",
        "--holds",
        "plan",
        "--clear-awaiting-human",
    ]);
    fixture.fails(&[
        "checkpoint",
        "--move-gate",
        "Review",
        "--holds",
        "plan",
        "--awaiting-human",
        "Other",
    ]);
    assert_eq!(fixture.read(&file), before);
    // --drives is kept when given.
    fixture.ok(&[
        "checkpoint",
        "--move-gate",
        "Review",
        "--holds",
        "accept",
        "--drives",
        "none",
    ]);
    assert_eq!(
        fixture.ok(&["next", "--json"])["gates"],
        serde_json::json!([{"gate": "Review", "holds": "accept", "drives": "none"}])
    );
}

/// TC-cli-gate-holds-unstated: at build, a gate opened with `--drives review` and no
/// `--holds` is refused naming `--holds accept`, with the session file byte-identical;
/// with `--holds accept` it saves, and at accept `--drives review` alone saves
/// (REQ-cli-030, #506).
#[test]
fn drives_without_holds_is_refused_away_from_its_stage() {
    let fixture = Fixture::new();
    fixture.init();
    let file = fixture.session_file();
    let before = fixture.read(&file);
    let refused = fixture.fails(&[
        "checkpoint",
        "--awaiting-human",
        "Review",
        "--drives",
        "review",
    ]);
    assert!(refused.contains("refused:gate-holds-unstated"), "{refused}");
    assert!(refused.contains("--holds accept"), "{refused}");
    assert!(refused.contains("--holds intent"), "{refused}");
    let refused = fixture.fails(&[
        "checkpoint",
        "--awaiting-human",
        "Scope",
        "--drives",
        "approve",
    ]);
    assert!(refused.contains("--holds plan"), "{refused}");
    assert_eq!(fixture.read(&file), before);
    // `none` belongs to no stage, so it needs no --holds.
    fixture.ok(&["checkpoint", "--awaiting-human", "Note", "--drives", "none"]);
    fixture.ok(&[
        "checkpoint",
        "--awaiting-human",
        "Review",
        "--drives",
        "review",
        "--holds",
        "accept",
    ]);
    assert_eq!(
        fixture.ok(&["next", "--json"])["gates"][1],
        serde_json::json!({"gate": "Review", "holds": "accept", "drives": "review"})
    );
    // #513 review: re-passing that open gate with `--drives review` and no `--holds` is
    // refused too, as REQ-cli-030 says, and leaves it as it was.
    let before = fixture.read(&file);
    let refused = fixture.fails(&[
        "checkpoint",
        "--awaiting-human",
        "Review",
        "--drives",
        "review",
    ]);
    assert!(refused.contains("refused:gate-holds-unstated"), "{refused}");
    assert_eq!(fixture.read(&file), before);
}

/// REQ-cli-088 (fix-543), TC-cli-close-gate-idempotent: a repeated `--close-gate`
/// whose exact text matches a gate the Timeline already shows closed exits 0 with
/// `already closed by <actor> at <time>`, saving nothing and writing no transition.
/// A still-open gate closes as today, and a mismatched gate text still errors with
/// `refused:gate-not-open` (the delta's modified REQ-cli-050).
#[test]
fn an_already_closed_gate_accepts_a_repeated_close_exit_zero_with_the_original_actor_and_time() {
    let fixture = Fixture::new();
    fixture.configure_human();
    fixture.init();
    let file = fixture.session_file();
    fixture.ok(&["checkpoint", "--awaiting-human", "Scope approval"]);
    fixture.ok(&close_gate_args("Scope approval"));
    // The original close's time, as the Timeline's gate-closed entry writes it.
    let timeline = fixture
        .read(&file)
        .split_once("## Timeline")
        .unwrap()
        .1
        .to_string();
    let entry = timeline
        .lines()
        .find(|line| line.contains("· gate-closed ·") && line.contains("Scope approval"))
        .expect("no gate-closed Timeline entry");
    let at = entry
        .trim_start_matches("- ")
        .split(" · ")
        .next()
        .unwrap()
        .to_string();
    let before = fixture.read(&file);
    // The repeated close: exit 0, the already-closed line, and nothing saved.
    let repeated = fixture.ok_text(&close_gate_args("Scope approval"));
    assert!(
        repeated.contains("already closed by SYNTHETIC-human at "),
        "{repeated}"
    );
    assert!(repeated.contains(&at), "{repeated}");
    assert_eq!(
        fixture.read(&file),
        before,
        "the repeated close changed the record"
    );
    // AC5: a still-open gate closes as today; a mismatched text still errors.
    fixture.ok(&["checkpoint", "--awaiting-human", "Another gate"]);
    let open_before = fixture.read(&file);
    fixture.ok(&close_gate_args("Another gate"));
    assert!(
        fixture.read(&file) != open_before,
        "the still-open gate did not close"
    );
    let after_open = fixture.read(&file);
    let refused = fixture.fails(&close_gate_args("Never opened"));
    assert!(refused.contains("refused:gate-not-open"), "{refused}");
    assert_eq!(
        fixture.read(&file),
        after_open,
        "the refusal changed the record"
    );
}

/// A `checkpoint --close-gate <gate>` command line with the four relay values.
fn close_gate_args(gate: &str) -> Vec<&str> {
    vec![
        "checkpoint",
        "--close-gate",
        gate,
        "--decided-by",
        "SYNTHETIC-human",
        "--words",
        "Approve the scope",
        "--where",
        "pi chat test, 2026-12-19",
        "--recorded-by",
        "SYNTHETIC-agent",
    ]
}

/// REQ-cli-090 (chough #544), TC-cli-relayed-approval-decision-passthrough-wording:
/// when a relayed approval's gate close drives the native approve, the sentence
/// chough writes into the session's Decisions and why describes the passthrough —
/// `native approval driven by the gate close as <actor>`, with the relayed-claim
/// marker adjacent — and never the old `ran specsync change approve <change> as
/// <actor>` form, which read as an agent running an approve command in the human's
/// name. The close's `--json` report and the JSON session view carry the same
/// sentence. A session recorded before this change keeps its recorded sentence:
/// records are append-only and are never rewritten.
#[test]
fn a_gate_driven_native_approval_is_recorded_as_passthrough_with_the_relayed_claim_marker() {
    const ID: &str = "human-change";
    const SCOPE: &str = "Scope approval";
    const NEW: &str = "native approval driven by the gate close as SYNTHETIC-actor (relayed: human words quoted above, recorded by SYNTHETIC-agent; a relayed claim, not authenticated)";
    const OLD: &str = "ran specsync change approve human-change as SYNTHETIC-actor";

    let fixture = Fixture::new();
    fixture.stubs();
    fixture.native("approved");
    fixture.init();
    fixture.ok(&["checkpoint", "--native-change", ID]);
    fixture.write(
        ".chough/local/identity.toml",
        "[[human]]\nname = \"SYNTHETIC Person\"\naliases = [\"SYNTHETIC-human\"]\nspecsync_actor = \"SYNTHETIC-actor\"\n",
    );
    fixture.ok(&["checkpoint", "--awaiting-human", SCOPE, "--holds", "plan"]);
    let file = fixture.session_file();

    let closed = fixture.ok(&[
        "checkpoint",
        "--close-gate",
        SCOPE,
        "--decided-by",
        "SYNTHETIC-human",
        "--words",
        "yes, go",
        "--where",
        "SYNTHETIC chat, 2026-11-11",
        "--recorded-by",
        "SYNTHETIC-agent",
    ]);

    // The decision written into the session names the passthrough, and the old form
    // appears nowhere in the session.
    let decisions = fixture.checkpoint()["decisions"]
        .as_array()
        .unwrap()
        .clone();
    let decision = decisions.last().unwrap().as_str().unwrap().to_string();
    assert!(decision.ends_with(&format!("; {NEW}")), "{decision}");
    let session = fixture.read(&file);
    assert!(
        !session.contains("ran specsync change approve"),
        "the old form survived into the session: {session}"
    );

    // The close's --json report and the JSON session view carry the same sentence.
    assert_eq!(
        closed["relayed_decision"]["native_step"]["ran"], NEW,
        "{closed:#}"
    );
    assert!(
        decisions
            .iter()
            .any(|entry| entry.as_str().unwrap().ends_with(NEW)),
        "{decisions:?}"
    );

    // A session recorded before this change keeps its recorded sentence: plant the
    // old form where the close wrote the new one, as a pre-change record holds it.
    let planted = session.replace(NEW, OLD);
    assert_ne!(planted, session, "the new sentence was not in the session");
    fixture.write(&file, &planted);
    let before = std::fs::read(fixture.root().join(&file)).unwrap();
    for view in [
        vec!["checkpoint"],
        vec!["next"],
        vec!["context"],
        vec!["status"],
    ] {
        fixture.ok_text(&view);
    }
    assert_eq!(
        std::fs::read(fixture.root().join(&file)).unwrap(),
        before,
        "a reader rewrote the pre-change record"
    );
    // A later save appends its own entries and keeps the recorded decision verbatim:
    // it never rewrites the sentence a prior build recorded.
    fixture.ok(&[
        "checkpoint",
        "--awaiting-human",
        "Second gate",
        "--holds",
        "design",
    ]);
    let after = fixture.read(&file);
    assert!(
        after.contains(OLD),
        "the pre-change decision was rewritten: {after}"
    );
    assert!(
        !after.contains(NEW),
        "the pre-change record gained the new sentence: {after}"
    );
}
