//! Stage lag (REQ-cli-081, #506): the session's stage behind its native change, such as
//! a change approved and verified while the session is still at intent. Chough only
//! reports it; it never moves the stage, changes a gate or changes native state.

use crate::checkpoint::Checkpoint;
use serde_json::{Value, json};

/// Open gates named in the note; the rest are counted.
const GATES_NAMED: usize = 3;

/// A session behind its native change.
#[derive(Debug, PartialEq)]
pub(super) struct Lag {
    pub(super) native_state: String,
    pub(super) stage: String,
    /// The stage `chough stage advance --to` should reach.
    pub(super) advance_to: &'static str,
    /// Open gates that hold a stage the advance would leave, with the stage each holds.
    pub(super) gates: Vec<(String, String)>,
}

/// The earliest stage a native state belongs to, and the stage to advance to from
/// before it: an approved or implementing change belongs at plan or later and goes on
/// to build; a verifying one belongs at build or later and goes on to accept.
fn expected(native_state: &str) -> Option<(&'static str, &'static str)> {
    match native_state {
        "approved" | "implementing" => Some(("plan", "build")),
        "verifying" => Some(("build", "accept")),
        _ => None,
    }
}

/// The lag of `session` given the native state SpecSync reports, or None. A side stage,
/// a paused session or a state with no expected stage shows none.
pub(super) fn lag(session: &Checkpoint, native_state: &str) -> Option<Lag> {
    let (earliest, advance_to) = expected(native_state)?;
    let stage = session.stage.current.as_str();
    if session.stage.status == "paused" || !crate::stage::is_main(stage) {
        return None;
    }
    let here = crate::stage::position(stage)?;
    if here >= crate::stage::position(earliest)? {
        return None;
    }
    let target = crate::stage::position(advance_to)?;
    let gates = session
        .awaiting_human
        .iter()
        .filter_map(|gate| {
            let holds = crate::session_md::gate(session, gate).holds;
            crate::stage::position(&holds)
                .filter(|held| (here..target).contains(held))
                .map(|_| (gate.clone(), holds))
        })
        .collect();
    Some(Lag {
        native_state: native_state.to_string(),
        stage: stage.to_string(),
        advance_to,
        gates,
    })
}

/// Longest gate a command in the note spells out; a longer one is `<gate>`.
const TYPED_LIMIT: usize = 200;

/// Characters a shell still reads inside double quotes, plus `!` (history expansion).
const SHELL_SPECIAL: [char; 5] = ['"', '$', '`', '\\', '!'];

/// The gate as a command may show it, inside double quotes: itself when clean, short
/// and free of anything the shell reads there, otherwise `<gate>` (REQ-records-006),
/// whose text `chough gate list` gives. A copied command then never runs anything but
/// itself (#513 review).
fn typed(gate: &str) -> String {
    if gate.len() <= TYPED_LIMIT
        && !gate.contains(SHELL_SPECIAL)
        && crate::leaks::unshowable(gate).is_none()
    {
        gate.to_string()
    } else {
        "<gate>".to_string()
    }
}

impl Lag {
    /// One paragraph naming the lag, the advance and how to get past the gates that
    /// refuse it. Gates appear only inside commands, so the text stays bounded.
    pub(super) fn note(&self, change: &str) -> String {
        let mut note = format!(
            "native change {change} is {}, but the session is still at {}: run `chough stage advance --to {}`.",
            self.native_state, self.stage, self.advance_to
        );
        match self.gates.as_slice() {
            [] => {}
            [(gate, holds)] => {
                let gate = typed(gate);
                note.push_str(&format!(
                    " An open gate holds {holds}, so that advance is refused until it is closed with the human's decision (`chough checkpoint --close-gate \"{gate}\"`) or moved to the stage its decision belongs to (`chough checkpoint --move-gate \"{gate}\" --holds <stage>`; it stays open)."
                ));
            }
            gates => note.push_str(&format!(
                " {} open gates hold stages that advance leaves, so it is refused until each is closed with the human's decision (`chough checkpoint --close-gate \"<gate>\"`) or moved to the stage its decision belongs to (`chough checkpoint --move-gate \"<gate>\" --holds <stage>`; it stays open); `chough gate list` names them.",
                gates.len()
            )),
        }
        note
    }

    pub(super) fn to_json(&self, change: &str) -> Value {
        json!({
            "native_state": self.native_state,
            "stage": self.stage,
            "advance_to": self.advance_to,
            // Bounded as the note is: at most GATES_NAMED, with the total.
            "gates": self
                .gates
                .iter()
                .take(GATES_NAMED)
                .map(|(gate, holds)| json!({"gate": crate::cut(gate), "holds": holds}))
                .collect::<Vec<_>>(),
            "gates_total": self.gates.len(),
            "note": self.note(change),
        })
    }
}

/// The note for the active session after `chough change approve` or `check` wrote
/// native state, read with one native status read; None when there is no lag or
/// anything cannot be read. It never writes.
pub(super) fn after_native_step(root: &std::path::Path, change: &str) -> Option<String> {
    let session = crate::checkpoint::read_checkpoint_unlocked(root).ok()?;
    if session.native_change.as_deref() != Some(change) {
        return None;
    }
    let crate::stage::NativeState::State(state, _) =
        crate::stage::native_state(root, Some(change)).ok()?
    else {
        return None;
    };
    lag(&session, &state).map(|lag| lag.note(change))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(stage: &str, status: &str, gates: &[(&str, &str)]) -> Checkpoint {
        let mut session =
            crate::checkpoint::new_checkpoint("SYNTHETIC lag".into(), "FLOW".into(), vec![]);
        session.stage.current = stage.into();
        session.stage.status = status.into();
        for (gate, holds) in gates {
            session.awaiting_human.push((*gate).into());
            session.meta.gates.push(crate::session_md::GateMeta {
                gate: (*gate).into(),
                holds: (*holds).into(),
                drives: String::new(),
                opened: String::new(),
            });
        }
        session
    }

    /// REQ-cli-081: approved and implementing belong at plan or later and go on to
    /// build; verifying belongs at build or later and goes on to accept; any other state
    /// shows no lag.
    #[test]
    fn each_native_state_has_its_earliest_stage() {
        for state in ["approved", "implementing"] {
            for stage in ["intent", "design"] {
                let lag = lag(&at(stage, "active", &[]), state).unwrap();
                assert_eq!((lag.stage.as_str(), lag.advance_to), (stage, "build"));
            }
            for stage in ["plan", "build", "test", "accept"] {
                assert!(
                    lag(&at(stage, "active", &[]), state).is_none(),
                    "{state} at {stage}"
                );
            }
        }
        for stage in ["intent", "design", "plan"] {
            assert_eq!(
                lag(&at(stage, "active", &[]), "verifying")
                    .unwrap()
                    .advance_to,
                "accept"
            );
        }
        for stage in ["build", "test", "accept"] {
            assert!(lag(&at(stage, "active", &[]), "verifying").is_none());
        }
        for state in ["draft", "archived", "unknown"] {
            assert!(lag(&at("intent", "active", &[]), state).is_none());
        }
    }

    /// A paused session and a side stage show no lag.
    #[test]
    fn a_paused_session_or_a_side_stage_shows_none() {
        assert!(lag(&at("intent", "paused", &[]), "approved").is_none());
        assert!(lag(&at("bugs", "active", &[]), "approved").is_none());
    }

    /// Only gates holding a stage the advance leaves are named: one by its text, several
    /// by count with placeholders.
    #[test]
    fn only_gates_the_advance_leaves_are_named() {
        let one = at(
            "intent",
            "active",
            &[("Review", "intent"), ("Ship", "release")],
        );
        let lag = lag(&one, "verifying").unwrap();
        assert_eq!(
            lag.gates,
            vec![("Review".to_string(), "intent".to_string())]
        );
        let note = lag.note("c1");
        assert!(
            note.contains("`chough checkpoint --move-gate \"Review\" --holds <stage>`"),
            "{note}"
        );
        let two = at("intent", "active", &[("A", "intent"), ("B", "plan")]);
        let note = super::lag(&two, "verifying").unwrap().note("c1");
        assert!(note.contains("2 open gates hold stages"), "{note}");
        assert!(note.contains("--move-gate \"<gate>\""), "{note}");
        assert!(!note.contains("\"A\""), "{note}");
    }

    /// #513 review: a gate the shell would read inside double quotes, a long one or an
    /// unshowable one is `<gate>` in a suggested command.
    #[test]
    fn a_gate_unsafe_to_paste_is_a_placeholder() {
        assert_eq!(typed("Implementation review"), "Implementation review");
        for gate in [
            "x\"; touch /tmp/pwn; #",
            "cost $HOME",
            "run `id`",
            "back\\slash",
            "wow!",
        ] {
            assert_eq!(typed(gate), "<gate>", "{gate}");
        }
        assert_eq!(typed(&"g".repeat(TYPED_LIMIT + 1)), "<gate>");
    }
}
