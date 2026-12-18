//! Stage lag (REQ-cli-081, #506): the session's stage behind its native change, such as
//! a change approved and verified while the session is still at intent. Chough only
//! reports it; it never moves the stage, changes a gate or changes native state.

use crate::checkpoint::Checkpoint;
use serde_json::{Value, json};

/// Open gates named in the note; the rest are counted.
const GATES_NAMED: usize = 3;

/// A session behind its native change.
#[derive(Debug, PartialEq)]
pub(crate) struct Lag {
    pub(crate) native_state: String,
    pub(crate) stage: String,
    /// The stage `chough stage advance --to` should reach.
    pub(crate) advance_to: &'static str,
    /// Open gates that hold a stage the advance would leave, with the stage each holds.
    pub(crate) gates: Vec<(String, String)>,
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
pub(crate) fn lag(session: &Checkpoint, native_state: &str) -> Option<Lag> {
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

/// The gate as a command may show it: itself when clean, otherwise `<gate>`
/// (REQ-records-006).
fn typed(gate: &str) -> String {
    match crate::leaks::unshowable(gate) {
        None => gate.to_string(),
        Some(_) => "<gate>".to_string(),
    }
}

impl Lag {
    /// One paragraph naming the lag, the advance and each gate that refuses it.
    pub(crate) fn note(&self, change: &str) -> String {
        let mut note = format!(
            "native change {change} is {}, but the session is still at {}: run `chough stage advance --to {}`.",
            self.native_state, self.stage, self.advance_to
        );
        for (gate, holds) in self.gates.iter().take(GATES_NAMED) {
            let gate = typed(gate);
            note.push_str(&format!(
                " The gate \"{gate}\" holds {holds}, so that advance is refused until it is closed with the human's decision (`chough checkpoint --close-gate \"{gate}\"`) or moved to the stage its decision belongs to (`chough checkpoint --move-gate \"{gate}\" --holds <stage>`; it stays open)."
            ));
        }
        let rest = self.gates.len().saturating_sub(GATES_NAMED);
        if rest > 0 {
            note.push_str(&format!(
                " {rest} more gates hold it; `chough gate list` names them."
            ));
        }
        note
    }

    pub(crate) fn to_json(&self, change: &str) -> Value {
        json!({
            "native_state": self.native_state,
            "stage": self.stage,
            "advance_to": self.advance_to,
            "gates": self.gates.iter().map(|(gate, holds)| json!({"gate": crate::cut(gate), "holds": holds})).collect::<Vec<_>>(),
            "note": self.note(change),
        })
    }
}

/// The note for the active session after `chough change approve` or `check` wrote
/// native state, read with one native status read; None when there is no lag or
/// anything cannot be read. It never writes.
pub(crate) fn after_native_step(root: &std::path::Path, change: &str) -> Option<String> {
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
