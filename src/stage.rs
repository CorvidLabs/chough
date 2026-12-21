//! Stage routing. Native SpecSync status decides gate eligibility; this module only
//! records transitions and refuses those that native state does not allow.

use crate::checkpoint::{Caller, Checkpoint, read_checkpoint, save_checkpoint};
use crate::policy::{Policy, sdd_policy};
use crate::records::{
    NATIVE_RECORD_LIMIT, NativeJson, ensure_text, head_revision, is_digest, local_path,
    native_json, now, print_json, read_native_record,
};
use crate::{bugs, evidence, prefs};
use anyhow::{Result, bail, ensure};
use clap::Subcommand;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::io::Write;
use std::path::Path;

/// Every stage with its kind. `references/stages.md` documents the same names.
pub(super) const STAGES: &[(&str, &str)] = &[
    ("intent", "main"),
    ("design", "conditional"),
    ("plan", "main"),
    ("build", "main"),
    ("test", "main"),
    ("accept", "main"),
    ("done", "terminal"),
    ("release", "optional"),
    ("bugs", "side"),
    ("validate", "side"),
    ("librarian", "side"),
];
const ORDER: [&str; 7] = [
    "intent", "design", "plan", "build", "test", "accept", "done",
];
const BUILD_STATES: [&str; 3] = ["approved", "implementing", "verifying"];

pub(super) fn is_stage(name: &str) -> bool {
    STAGES.iter().any(|(stage, _)| *stage == name)
}

pub(super) fn is_main(name: &str) -> bool {
    ORDER.contains(&name)
}

pub(super) fn is_side(name: &str) -> bool {
    STAGES
        .iter()
        .any(|(stage, kind)| *stage == name && *kind == "side")
}

pub(super) fn position(name: &str) -> Option<usize> {
    ORDER.iter().position(|stage| *stage == name)
}

#[derive(Subcommand)]
pub(super) enum StageCommand {
    /// Show the current stage, recent transitions and the valid transitions.
    Show,
    /// Move to the next main stage, subject to native gates.
    Advance {
        #[arg(long)]
        note: Option<String>,
        /// Move through each main stage up to this one on one native read; every step is
        /// checked before any transition is recorded (REQ-cli-052).
        #[arg(long)]
        to: Option<String>,
        /// Why the move goes on with no human decision recorded for a plan or accept that
        /// no native lifecycle gates; `--to` across one needs it, and it lands in the
        /// Timeline (REQ-cli-031, #390).
        #[arg(long)]
        reason: Option<String>,
    },
    /// Record another iteration within the current stage.
    Iterate {
        #[arg(long)]
        note: String,
    },
    /// Skip the current stage with a recorded reason and move to the next one.
    Skip {
        #[arg(long)]
        reason: String,
    },
    /// Return to an earlier main stage; history is kept and refresh targets are named.
    Back {
        #[arg(long)]
        to: String,
        #[arg(long)]
        reason: String,
    },
    /// Start again from a main stage (intent by default); history is kept.
    Reset {
        #[arg(long, default_value = "intent")]
        to: String,
        #[arg(long)]
        reason: String,
    },
    /// Pause work in the current stage.
    Pause {
        #[arg(long)]
        reason: String,
    },
    /// Resume the paused stage with the same scope, preferences and gates.
    Resume,
    /// Enter a side stage (bugs, validate, librarian) or, when authorized, release.
    Enter {
        stage: String,
        #[arg(long)]
        reason: String,
    },
    /// Leave a side stage and return to its caller.
    Return {
        #[arg(long)]
        note: Option<String>,
    },
    /// Record a move to the next main stage that already happened, at its original
    /// time with the commit and quote it rests on. Every advance refusal applies and
    /// native state is read now; no human approval or review is recorded.
    Backfill {
        /// When the move happened: `YYYY-MM-DDTHH:MM:SSZ` or Unix seconds.
        #[arg(long)]
        at: String,
        /// The commit the move rests on; it must be an ancestor of HEAD.
        #[arg(long)]
        commit: String,
        /// The human's or the record's words, kept verbatim as evidence only.
        #[arg(long)]
        quote: String,
        #[arg(long)]
        note: Option<String>,
    },
}

/// Evidence for a transition recorded after it happened (REQ-history-005). The
/// transition's `at_unix_seconds` is the original time; this is evidence only.
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Backfill {
    pub(super) recorded_at_unix_seconds: u64,
    pub(super) commit: String,
    pub(super) quote: String,
}

/// A human decision an agent recorded on someone's behalf (REQ-history-010): who is
/// said to have decided, their words verbatim, where and when they said it, and the
/// agent that recorded it. A relayed claim, not authenticated.
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct RelayedBy {
    pub(super) decided_by: String,
    pub(super) words: String,
    #[serde(rename = "where")]
    pub(super) place: String,
    pub(super) recorded_by: String,
    /// The digest of the one-screen summary the decision was given on, with the list
    /// it came from (REQ-history-014); both or neither.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) summary_digest: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) list: Option<String>,
    /// The SpecSync command the close ran as the human and the SpecSync actor it ran as
    /// (REQ-records-008), when the gate drove a native step; both or neither.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) native: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) actor: Option<String>,
}

/// Whether `value` is exactly `length` lowercase hex digits.
pub(super) fn lowercase_hex(value: &str, length: usize) -> bool {
    value.len() == length
        && value
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// The bound of each relay value, the checkpoint text bound.
pub(super) const RELAY_TEXT_LIMIT: usize = 4_096;

impl RelayedBy {
    /// The four values with their flag names, in order.
    pub(super) fn fields(&self) -> [(&'static str, &str); 4] {
        [
            ("decided_by", &self.decided_by),
            ("words", &self.words),
            ("where", &self.place),
            ("recorded_by", &self.recorded_by),
        ]
    }
}

/// Refuse a transition whose relay is not a valid gate-closed relay (REQ-history-010).
pub(super) fn validate_relay(transition: &Transition) -> Result<()> {
    let Some(relay) = &transition.relayed_by else {
        return Ok(());
    };
    ensure!(
        transition.kind == GATE_CLOSED,
        "invalid transition payload: relayed_by is only allowed on gate-closed, not {}",
        transition.kind
    );
    for (key, value) in relay.fields() {
        ensure!(
            !value.trim().is_empty() && value.len() <= RELAY_TEXT_LIMIT,
            "invalid transition payload: relayed_by.{key} must be non-blank and at most {RELAY_TEXT_LIMIT} bytes"
        );
    }
    match (&relay.summary_digest, &relay.list) {
        (None, None) => {}
        (Some(digest), Some(list)) => ensure!(
            lowercase_hex(digest, 64) && lowercase_hex(list, 12),
            "invalid transition payload: relayed_by.summary_digest must be 64 and relayed_by.list 12 lowercase hex digits"
        ),
        _ => anyhow::bail!(
            "invalid transition payload: relayed_by.summary_digest and relayed_by.list go together"
        ),
    }
    match (&relay.native, &relay.actor) {
        (None, None) => {}
        (Some(native), Some(actor)) => {
            for (key, value) in [("native", native), ("actor", actor)] {
                ensure!(
                    !value.trim().is_empty() && value.len() <= RELAY_TEXT_LIMIT,
                    "invalid transition payload: relayed_by.{key} must be non-blank and at most {RELAY_TEXT_LIMIT} bytes"
                );
            }
        }
        _ => anyhow::bail!(
            "invalid transition payload: relayed_by.native and relayed_by.actor go together"
        ),
    }
    Ok(())
}

/// A lifecycle record of a native change that changed outside Chough (REQ-history-013):
/// the change, each watched file added, changed or removed, and the change's state
/// before and after.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct DirectWrite {
    pub(super) change: String,
    pub(super) files: Vec<WrittenFile>,
    pub(super) before_state: Option<String>,
    pub(super) after_state: Option<String>,
}

/// One watched file of a direct write and how it changed.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub(super) struct WrittenFile {
    pub(super) path: String,
    pub(super) change: String,
}

/// The kind of a `direct-native-write` event (REQ-history-013).
pub(super) const DIRECT_WRITE: &str = "direct-native-write";

/// Refuse a transition whose direct write is invalid or on the wrong kind
/// (REQ-history-013).
pub(super) fn validate_direct_write(transition: &Transition) -> Result<()> {
    let Some(write) = &transition.direct_write else {
        ensure!(
            transition.kind != DIRECT_WRITE,
            "invalid transition payload: {DIRECT_WRITE} needs direct_write"
        );
        return Ok(());
    };
    ensure!(
        transition.kind == DIRECT_WRITE,
        "invalid transition payload: direct_write is only allowed on {DIRECT_WRITE}, not {}",
        transition.kind
    );
    ensure!(
        transition.from == transition.to,
        "invalid transition payload: a {DIRECT_WRITE} event stays in its stage"
    );
    ensure!(
        !write.change.trim().is_empty()
            && !write.files.is_empty()
            && write.files.iter().all(|file| {
                crate::direct_writes::WATCHED.contains(&file.path.as_str())
                    && matches!(file.change.as_str(), "added" | "changed" | "removed")
            }),
        "invalid transition payload: direct_write needs its change and each watched file with added, changed or removed"
    );
    Ok(())
}

/// Every check of a transition's optional records.
pub(super) fn validate_records(transition: &Transition) -> Result<()> {
    ensure!(
        transition.kind != START || transition.from == transition.to,
        "invalid transition payload: a start entry stays in the stage the session starts in"
    );
    validate_relay(transition)?;
    validate_direct_write(transition)?;
    validate_gate_and_correction(transition)
}

/// `holds` and `drives` belong to gate-opened and gate-moved entries, and `corrects`,
/// which a correction needs, to corrections only.
fn validate_gate_and_correction(transition: &Transition) -> Result<()> {
    let placed = transition.kind == GATE_OPENED || transition.kind == GATE_MOVED;
    ensure!(
        placed || (transition.holds.is_none() && transition.drives.is_none()),
        "invalid transition payload: holds and drives are only allowed on gate-opened and gate-moved, not {}",
        transition.kind
    );
    if let Some(holds) = &transition.holds {
        ensure!(
            is_stage(holds),
            "invalid transition payload: holds names no stage"
        );
    }
    if let Some(drives) = &transition.drives {
        ensure!(
            crate::humans::Drives::parse(drives).is_some(),
            "invalid transition payload: drives is approve, review or none"
        );
    }
    let correction = transition.kind == CORRECTION;
    match &transition.corrects {
        Some(target) => ensure!(
            correction
                && target
                    .strip_prefix('^')
                    .is_some_and(crate::session_md::valid_entry_id),
            "invalid transition payload: corrects is `^t-xxxxxx` and only allowed on a correction"
        ),
        None => ensure!(
            !correction,
            "invalid transition payload: a correction names the entry it corrects"
        ),
    }
    Ok(())
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Transition {
    pub(super) schema_version: u32,
    pub(super) at_unix_seconds: u64,
    pub(super) kind: String,
    pub(super) from: String,
    pub(super) to: String,
    #[serde(default)]
    pub(super) reason: Option<String>,
    #[serde(default)]
    pub(super) gate: Option<String>,
    #[serde(default)]
    pub(super) revision: Option<String>,
    #[serde(default)]
    pub(super) refresh: Vec<String>,
    /// Present only on a backfilled move, so other records keep their bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) backfill: Option<Backfill>,
    /// Present only on a gate-closed record of a relayed decision (REQ-history-010).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) relayed_by: Option<RelayedBy>,
    /// Present only on a `direct-native-write` event (REQ-history-013).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) direct_write: Option<DirectWrite>,
    /// The acting agent, when known (REQ-records-007): the entry's `by` field, an
    /// unauthenticated claim.
    #[serde(default, rename = "by", skip_serializing_if = "Option::is_none")]
    pub(super) actor: Option<crate::actor::Actor>,
    /// On a `gate-opened` entry, the stage the gate holds and the step it drives
    /// (REQ-cli-030).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) holds: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) drives: Option<String>,
    /// On a `correction` entry, the entry it corrects, as `^t-xxxxxx` (REQ-history-015).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) corrects: Option<String>,
    /// On a `gate-closed` entry of a gate `chough doctor --fix --reason` withdrew, that
    /// reason in the person's words (REQ-history-012, #250).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) withdrawn: Option<String>,
}

/// An append-only correction of an earlier entry (REQ-history-015); it starts and ends
/// no stage segment.
pub(super) const CORRECTION: &str = "correction";

/// The first entry of a session, which `chough init` and `chough session new` write
/// (REQ-history-002, F11): it starts the first stage segment and ends none.
pub(super) const START: &str = "start";

/// Whether `kind` is a Timeline entry kind (REQ-history-002).
pub(super) fn is_kind(kind: &str) -> bool {
    STAGE_KINDS.contains(&kind)
        || [
            START,
            GATE_OPENED,
            GATE_MOVED,
            GATE_CLOSED,
            DIRECT_WRITE,
            CORRECTION,
        ]
        .contains(&kind)
}

/// Queue a new session's `start` entry, from and to the stage it starts in, with
/// `text`, its objective or key (REQ-history-002).
pub(super) fn log_start(root: &Path, session: &mut Checkpoint, text: &str) -> Result<()> {
    let stage = session.stage.current.clone();
    log_transition_at(
        root,
        session,
        START,
        (&stage, &stage),
        Some(text),
        None,
        vec![],
        None,
        None,
    )
}

/// What native lifecycle state allows, without inventing any of it.
pub(super) struct Gate {
    pub(super) allowed: bool,
    pub(super) label: String,
    pub(super) detail: String,
}

/// Native lifecycle state for the checkpoint's change.
#[derive(Clone)]
pub(super) enum NativeState {
    NotConfigured,
    Disabled,
    PolicyInvalid(String),
    NoChange,
    State(String, Value),
    Unknown(String),
}

/// Whether the project has a native SpecSync configuration.
pub(super) fn native_configured(root: &Path) -> Result<bool> {
    Ok(local_path(root, ".specsync/config.toml")?.is_file()
        || local_path(root, ".specsync/config.json")?.is_file())
}

/// Native state decided without a status read, or the change whose status decides it.
fn native_prelude<'a>(
    root: &Path,
    change: Option<&'a str>,
) -> Result<std::result::Result<&'a str, NativeState>> {
    if !native_configured(root)? {
        return Ok(Err(NativeState::NotConfigured));
    }
    match sdd_policy(root)? {
        Policy::Absent | Policy::Enabled(false) => return Ok(Err(NativeState::Disabled)),
        Policy::Invalid(reason) => return Ok(Err(NativeState::PolicyInvalid(reason))),
        Policy::Enabled(true) => {}
    }
    Ok(change.ok_or(NativeState::NoChange))
}

fn state_from_response(response: &NativeJson) -> NativeState {
    let Some(value) = &response.value else {
        let section = &response.section;
        return NativeState::Unknown(format!(
            "{} ({}): {}",
            section.source, section.state, section.content
        ));
    };
    match value.pointer("/summary/state").and_then(Value::as_str) {
        Some(state) => NativeState::State(state.to_string(), value.clone()),
        None => NativeState::Unknown(format!(
            "{}: no summary.state in the response",
            response.section.source
        )),
    }
}

pub(super) fn native_state(root: &Path, change: Option<&str>) -> Result<NativeState> {
    Ok(match native_prelude(root, change)? {
        Err(state) => state,
        Ok(change) => state_from_response(&native_json(
            root,
            "specsync",
            &["change", "status", change, "--json"],
        )),
    })
}

/// Native state from a status response already read, so one read serves a whole report.
/// `response` is the `specsync change status` read made whenever SpecSync is configured.
pub(super) fn native_state_from(
    root: &Path,
    change: Option<&str>,
    response: Option<&NativeJson>,
) -> Result<NativeState> {
    Ok(match (native_prelude(root, change)?, response) {
        (Err(state), _) => state,
        (Ok(_), Some(response)) => state_from_response(response),
        (Ok(_), None) => NativeState::Unknown("native status was not read".into()),
    })
}

fn status_command(change: Option<&str>) -> String {
    match change {
        Some(change) => format!("chough change status {change}"),
        None => "chough change status".into(),
    }
}

/// What a destination stage needs from the native lifecycle.
#[derive(Clone, Copy, PartialEq)]
enum Prerequisite {
    /// A valid definition approval: build.
    Approved,
    /// A valid approval, or an archived change: test and accept.
    ApprovedOrArchived,
    /// An archived change with authenticated terminal evidence: done.
    Archived,
}

fn prerequisite(destination: &str) -> Option<Prerequisite> {
    match destination {
        "build" => Some(Prerequisite::Approved),
        "test" | "accept" => Some(Prerequisite::ApprovedOrArchived),
        "done" => Some(Prerequisite::Archived),
        _ => None,
    }
}

/// Terminal evidence SpecSync reports for an archive that authenticates.
const ARCHIVE_VALIDITY: [&str; 3] = ["authenticated-history", "exact", "successor-covered"];

fn refused(label: String, detail: String) -> Gate {
    Gate {
        allowed: false,
        label,
        detail,
    }
}

/// The gate for reaching `destination`, or None when that stage has no prerequisite.
/// Every command that changes the main stage uses it, so each route meets the same rule.
pub(super) fn destination_gate(
    root: &Path,
    session: &Checkpoint,
    destination: &str,
) -> Result<Option<Gate>> {
    if prerequisite(destination).is_none() {
        return Ok(None);
    }
    let state = native_state(root, session.native_change.as_deref())?;
    Ok(gate_for_state(root, session, destination, state))
}

/// The gate for reaching `destination` given native state already read.
pub(super) fn gate_for_state(
    root: &Path,
    session: &Checkpoint,
    destination: &str,
    state: NativeState,
) -> Option<Gate> {
    let need = prerequisite(destination)?;
    let change = session.native_change.as_deref();
    let purpose = format!("Reaching {destination}");
    let status = status_command(change);
    Some(match state {
        NativeState::NotConfigured => Gate {
            allowed: true,
            label: "ungated:not-configured".into(),
            detail: "No native SpecSync configuration; this transition is not gated by a native lifecycle.".into(),
        },
        NativeState::Disabled => Gate {
            allowed: true,
            label: "ungated:sdd-disabled".into(),
            detail: "Native SDD is disabled or not adopted; this transition is not gated by a native lifecycle. Run `specsync change adopt` to gate stages.".into(),
        },
        NativeState::PolicyInvalid(reason) => refused(
            "refused:sdd-policy-invalid".into(),
            format!(
                "{purpose} cannot be checked, so it is refused: {reason}. SpecSync rejects this policy too (see `specsync change audit`); fix the file, or set \"enabled\": false in a valid policy to disable native gates deliberately."
            ),
        ),
        // REQ-cli-007 (#281): the session recorded, with a reason, that its work needs
        // no native change, so no native lifecycle gates this move. A human gate that
        // holds the stage still refuses it, before this is read.
        NativeState::NoChange if session.no_native_change.is_some() => Gate {
            allowed: true,
            label: "ungated:no-native-change-required".into(),
            detail: format!(
                "The session records that its work needs no native change: {}",
                session.no_native_change.as_deref().unwrap_or_default()
            ),
        },
        NativeState::NoChange => refused(
            "refused:no-native-change".into(),
            format!(
                "{purpose} needs the native change: record it with `chough checkpoint --native-change <id>`, or, when this work needs none (planning, docs or issues, say), record why with `chough checkpoint --no-native-change \"<reason>\"`."
            ),
        ),
        NativeState::Unknown(reason) => refused(
            "refused:native-unknown".into(),
            format!("{purpose} cannot be checked, so it is refused. {reason}. Run `{status}`."),
        ),
        NativeState::State(state, value) => native_gate(
            root,
            change.unwrap_or_default(),
            &purpose,
            need,
            &state,
            &value,
            &status,
        ),
    })
}

/// The native next action for a refusal, naming the status command once: when the
/// native next action already names it, no separate `Run` is added.
fn native_hint(next: &str, status: &str) -> String {
    if next.contains(status) {
        format!("Native next action: {next}.")
    } else {
        format!("Native next action: {next}. Run `{status}`.")
    }
}

/// A gate detail for the one-line next valid action: the part before the native next
/// action, which the views show on their own lines with the full gate detail.
fn action_detail(detail: &str) -> &str {
    detail
        .split_once(" Native next action")
        .map_or(detail, |(head, _)| head)
}

fn native_gate(
    root: &Path,
    change: &str,
    purpose: &str,
    need: Prerequisite,
    state: &str,
    value: &Value,
    status: &str,
) -> Gate {
    let next = shown_native_next(
        value
            .pointer("/summary/next_action")
            .and_then(Value::as_str)
            .unwrap_or("unknown"),
    );
    let archived = state == "archived";
    if need == Prerequisite::Archived || (need == Prerequisite::ApprovedOrArchived && archived) {
        if !archived {
            return refused(
                format!("refused:native-{state}"),
                format!(
                    "{purpose} needs native state archived; it is {state}. {}",
                    native_hint(&next, status)
                ),
            );
        }
        let validity = value
            .pointer("/summary/terminal_evidence/validity")
            .and_then(Value::as_str);
        return match validity {
            Some(validity) if ARCHIVE_VALIDITY.contains(&validity) => Gate {
                allowed: true,
                label: "native:archived".into(),
                detail: format!("Native state is archived; its terminal evidence is {validity}."),
            },
            other => refused(
                format!("refused:native-archive-{}", other.unwrap_or("unreported")),
                format!(
                    "{purpose} needs an archive whose terminal evidence authenticates; summary.terminal_evidence.validity is {}. {}",
                    other.unwrap_or("not reported"),
                    native_hint(&next, status)
                ),
            ),
        };
    }
    if !BUILD_STATES.contains(&state) {
        let wanted = if need == Prerequisite::ApprovedOrArchived {
            "approved, implementing, verifying or archived"
        } else {
            "approved, implementing or verifying"
        };
        return refused(
            format!("refused:native-{state}"),
            format!(
                "{purpose} needs native state {wanted}; it is {state}. {}",
                native_hint(&next, status)
            ),
        );
    }
    let approval = value
        .pointer("/summary/approval_valid")
        .and_then(Value::as_bool);
    if approval != Some(true) {
        return refused(
            "refused:native-approval-invalid".into(),
            format!(
                "{purpose} needs a valid definition approval; native status reports approval_valid {}. {}",
                approval.map_or("missing".to_string(), |valid| valid.to_string()),
                native_hint(&next, status)
            ),
        );
    }
    if value
        .pointer("/summary/correction_valid")
        .and_then(Value::as_bool)
        == Some(false)
    {
        return refused(
            "refused:native-correction-invalid".into(),
            format!(
                "{purpose} needs valid native corrections; native status reports correction_valid false. {}",
                native_hint(&next, status)
            ),
        );
    }
    let deltas = match approved_deltas(root, change, value) {
        Deltas::Unchanged(modules) => {
            format!("approved deltas unchanged ({})", modules.join(", "))
        }
        Deltas::NoSpec => "no semantic deltas (no_spec_change)".into(),
        Deltas::Changed(modules) => {
            return refused(
                "refused:native-delta-changed".into(),
                format!(
                    "{purpose} needs the approved semantic deltas; the delta for {} changed after the definition approval, while native status still reports approval_valid true (SpecSync 6.1.1, BUG-0002). Restore the approved delta, or have the changed scope approved: {} Digests use SpecSync 6.1.1's {DELTA_DOMAIN} framing.",
                    modules.join(", "),
                    reapproval(change)
                ),
            );
        }
        Deltas::Unverifiable(reason) => {
            return refused(
                "refused:native-delta-unverifiable".into(),
                format!(
                    "{purpose} needs the approved semantic deltas, which cannot be compared: {reason}. Native next action: run {status}; Chough cannot confirm that the approved deltas are unchanged."
                ),
            );
        }
        Deltas::Unrecorded(reason) => {
            return refused(
                "refused:native-delta-unverifiable".into(),
                format!(
                    "{purpose} needs the approved semantic deltas, which cannot be compared: {reason}. An approval records the digests, and a status read cannot clear this: {}",
                    reapproval(change)
                ),
            );
        }
    };
    Gate {
        allowed: true,
        label: format!("native:{state}"),
        detail: format!("Native state is {state} with a valid definition approval; {deltas}."),
    }
}

/// SpecSync 6.1.1's domain for approved-delta digests.
const DELTA_DOMAIN: &str = "specsync.approved-delta.v1";

/// Whether the semantic deltas are the ones the latest definition approval recorded.
pub(super) enum Deltas {
    Unchanged(Vec<String>),
    NoSpec,
    /// Each module with what changed.
    Changed(Vec<String>),
    Unverifiable(String),
    /// The latest definition approval records no digests; only a new approval can.
    Unrecorded(String),
}

/// SpecSync 6.1.1's `FramedDigest` of one delta: SHA-256 over the length-framed domain,
/// module name and body, the body with CRLF normalized to LF.
fn delta_digest(module: &str, body: &[u8]) -> String {
    let mut text = Vec::with_capacity(body.len());
    let mut bytes = body.iter().peekable();
    while let Some(&byte) = bytes.next() {
        if !(byte == b'\r' && bytes.peek() == Some(&&b'\n')) {
            text.push(byte);
        }
    }
    let mut hash = Sha256::new();
    for (tag, value) in [
        ("domain", DELTA_DOMAIN.as_bytes()),
        ("module", module.as_bytes()),
        ("body", text.as_slice()),
    ] {
        hash.update((tag.len() as u64).to_be_bytes());
        hash.update(tag.as_bytes());
        hash.update((value.len() as u64).to_be_bytes());
        hash.update(value);
    }
    format!("{:x}", hash.finalize())
}

/// A module name SpecSync 6.1.1 accepts (`validate_module_name`): one plain path
/// segment with no separator, Windows-invalid or control character, no surrounding
/// space or trailing dot, no reserved device basename, and room for `.spec.md` in a
/// 255-byte component. Only such a name is read as `deltas/<module>.md`.
fn module_name(name: &str) -> bool {
    let mut components = Path::new(name).components();
    let segment = matches!(components.next(), Some(std::path::Component::Normal(_)))
        && components.next().is_none();
    let basename = name
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();
    let device = matches!(basename.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (basename.len() == 4
            && (basename.starts_with("COM") || basename.starts_with("LPT"))
            && matches!(basename.as_bytes()[3], b'1'..=b'9'));
    segment
        && !name.chars().any(|character| {
            character.is_control()
                || matches!(
                    character,
                    '/' | '\\' | '<' | '>' | ':' | '"' | '|' | '?' | '*'
                )
        })
        && name == name.trim()
        && !name.ends_with('.')
        && name.len() + ".spec.md".len() <= 255
        && !device
}

/// Read a native change file read-only within SpecSync's bound: `Ok(None)` when it is
/// missing, an error message when it cannot be read.
fn native_file(root: &Path, relative: &str) -> std::result::Result<Option<Vec<u8>>, String> {
    let path = local_path(root, relative).map_err(|error| format!("{relative}: {error:#}"))?;
    match read_native_record(&path, NATIVE_RECORD_LIMIT) {
        Ok(Some(bytes)) => Ok(Some(bytes)),
        Ok(None) => Err(format!(
            "{relative} is over the {NATIVE_RECORD_LIMIT}-byte bound"
        )),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(format!("{relative} cannot be read: {error}")),
    }
}

/// The `approved_delta_digests` of the effective definition approval of `change`, the
/// one SpecSync treats as effective: the one whose `digest` matches the current
/// definition digest, for every workflow version (BUG-0020), or the latest when status
/// reports no definition digest or none matches. `None` when that approval records no
/// digests, an error message when the ledger cannot be used.
fn approved_digests(
    root: &Path,
    change: &str,
    definition: Option<&str>,
) -> std::result::Result<Option<std::collections::BTreeMap<String, String>>, String> {
    let ledger_path = format!(".specsync/changes/{change}/approvals.json");
    let ledger = match native_file(root, &ledger_path)? {
        Some(bytes) => bytes,
        None => return Err(format!("the approval ledger {ledger_path} is missing")),
    };
    let malformed = || format!("the approval ledger {ledger_path} is malformed");
    let ledger = serde_json::from_slice::<Value>(&ledger).map_err(|_| malformed())?;
    let approvals = ledger
        .get("approvals")
        .and_then(Value::as_array)
        .ok_or_else(malformed)?;
    let definitions: Vec<&Value> = approvals
        .iter()
        .filter(|approval| approval.get("gate").and_then(Value::as_str) == Some("definition"))
        .collect();
    let effective = definition.and_then(|digest| {
        definitions
            .iter()
            .rev()
            .find(|approval| approval.get("digest").and_then(Value::as_str) == Some(digest))
    });
    let Some(approval) = effective.or(definitions.last()) else {
        return Err(format!("{ledger_path} has no definition approval"));
    };
    match approval.get("approved_delta_digests") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Object(map)) => {
            let mut digests = std::collections::BTreeMap::new();
            for (module, digest) in map {
                match digest.as_str() {
                    Some(digest)
                        if module_name(module)
                            && is_digest(digest)
                            && !digest.bytes().any(|byte| byte.is_ascii_uppercase()) =>
                    {
                        digests.insert(module.clone(), digest.to_string());
                    }
                    _ => return Err(malformed()),
                }
            }
            Ok(Some(digests))
        }
        Some(_) => Err(malformed()),
    }
}

/// #487: Whether `change`'s approval ledger already records a current definition approval
/// for the same relayed decision: the latest non-superseded definition approval matches
/// the resolved human's actor, its `approved_delta_digests` match the change's current
/// delta files on disk, and its note holds the exact decision words and citation (whether
/// the relay came through `chough change approve` or an earlier gate close). It reads the
/// native ledger and deltas only, starts no process and copies nothing; a missing,
/// malformed or silent ledger or unreadable delta reads as "not yet", so a close approves
/// as before.
pub(super) fn decision_already_approved(
    root: &Path,
    change: &str,
    human: &crate::humans::Human,
    words: &str,
    place: &str,
) -> bool {
    let (words, place) = (words.trim(), place.trim());
    if words.is_empty() || place.is_empty() {
        return false;
    }
    let ledger = format!(".specsync/changes/{change}/approvals.json");
    let Ok(Some(bytes)) = native_file(root, &ledger) else {
        return false;
    };
    let Ok(value) = serde_json::from_slice::<Value>(&bytes) else {
        return false;
    };
    let Some(approvals) = value.get("approvals").and_then(Value::as_array) else {
        return false;
    };
    let Some(latest) = approvals
        .iter()
        .rev()
        .find(|approval| approval.get("gate").and_then(Value::as_str) == Some("definition"))
    else {
        return false;
    };
    if latest.get("superseded").and_then(Value::as_bool) == Some(true) {
        return false;
    }
    let actor_matches = latest
        .get("actor")
        .and_then(Value::as_str)
        .is_some_and(|actor| {
            actor == human.specsync_actor
                || actor == human.name
                || human.aliases.iter().any(|alias| alias == actor)
        });
    if !actor_matches {
        return false;
    }
    if !latest
        .get("note")
        .and_then(Value::as_str)
        .is_some_and(|note| note_matches_decision(note, words, place))
    {
        return false;
    }
    let Some(current_deltas) = current_delta_digests(root, change) else {
        return false;
    };
    let approved_deltas = match latest.get("approved_delta_digests") {
        None | Some(Value::Null) => std::collections::BTreeMap::new(),
        Some(Value::Object(map)) => {
            let mut digests = std::collections::BTreeMap::new();
            for (module, digest) in map {
                match digest.as_str() {
                    Some(digest)
                        if module_name(module)
                            && is_digest(digest)
                            && !digest.bytes().any(|byte| byte.is_ascii_uppercase()) =>
                    {
                        digests.insert(module.clone(), digest.to_string());
                    }
                    _ => return false,
                }
            }
            digests
        }
        Some(_) => return false,
    };
    approved_deltas == current_deltas
}

/// Current delta digests on disk for `.specsync/changes/{change}/deltas/*.md`. Returns
/// `None` if the directory or any delta file cannot be read cleanly, so callers fail closed.
fn current_delta_digests(
    root: &Path,
    change: &str,
) -> Option<std::collections::BTreeMap<String, String>> {
    let relative = format!(".specsync/changes/{change}/deltas");
    let dir = local_path(root, &relative).ok()?;
    let entries = match std::fs::read_dir(&dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return Some(std::collections::BTreeMap::new());
        }
        Err(_) => return None,
    };
    let mut digests = std::collections::BTreeMap::new();
    for entry in entries {
        let entry = entry.ok()?;
        let name = entry.file_name().to_str()?.to_string();
        let Some(module) = name.strip_suffix(".md") else {
            continue;
        };
        if !module_name(module) {
            return None;
        }
        let bytes = native_file(root, &format!("{relative}/{name}")).ok()??;
        digests.insert(module.to_string(), delta_digest(module, &bytes));
    }
    Some(digests)
}

/// Whether an approval ledger note records the exact `(words, place)` decision on
/// anchored, structured field boundaries — either `chough change approve`'s
/// `relayed=...; decided-by=...; words=<words>; where=<place>` prefix or
/// `chough checkpoint --close-gate` / `chough gate record`'s
/// `Approved by <human> at the Chough gate "<gate>": "<words>" (<place>). Relayed and recorded by `
/// format — so a shorter prefix, substring, or quoted decision text inside another note
/// never falsely matches.
fn note_matches_decision(note: &str, words: &str, place: &str) -> bool {
    let relay_target = format!("words={words}; where={place}");
    if let Some(after_relayed) = note.strip_prefix("relayed=")
        && let Some((_, after_decided_by)) = after_relayed.split_once("; decided-by=")
        && let Some((_, after_actor)) = after_decided_by.split_once("; ")
        && let Some(after_target) = after_actor.strip_prefix(&relay_target)
        && (after_target.is_empty() || after_target.starts_with("; "))
    {
        return true;
    }
    if let Some(after_prefix) = note.strip_prefix("Approved by ")
        && let Some((_, after_gate_open)) = after_prefix.split_once(" at the Chough gate \"")
        && let Some((_, after_gate_close)) = after_gate_open.split_once("\": \"")
        && let Some(after_words) = after_gate_close.strip_prefix(words)
        && let Some(after_open_paren) = after_words.strip_prefix("\" (")
        && let Some(after_place) = after_open_paren.strip_prefix(place)
        && after_place.starts_with("). Relayed and recorded by ")
    {
        return true;
    }
    false
}

/// Compare the deltas of `change` with the digests its effective definition approval
/// recorded, as SpecSync 6.1.1 does before verification (REQ-cli-022, BUG-0020). It reads the
/// native approval ledger and deltas only, starts no process and copies nothing.
pub(super) fn approved_deltas(root: &Path, change: &str, value: &Value) -> Deltas {
    let directory = format!(".specsync/changes/{change}");
    let ledger_path = format!("{directory}/approvals.json");
    let definition = value
        .pointer("/summary/definition_digest")
        .and_then(Value::as_str);
    let approved = match approved_digests(root, change, definition) {
        Ok(approved) => approved,
        Err(reason) => return Deltas::Unverifiable(reason),
    };
    let Some(affected) = value
        .pointer("/change/affected_specs")
        .and_then(Value::as_array)
    else {
        return Deltas::Unverifiable("native status reports no change.affected_specs".into());
    };
    let mut modules = BTreeSet::new();
    for module in affected {
        match module.as_str().filter(|module| module_name(module)) {
            Some(module) => modules.insert(module.to_string()),
            None => {
                return Deltas::Unverifiable(format!(
                    "native status reports an invalid module name {module} in change.affected_specs"
                ));
            }
        };
    }
    let no_spec = value
        .pointer("/change/no_spec_change")
        .and_then(Value::as_bool)
        == Some(true);
    if let Some(approved) = &approved {
        modules.extend(approved.keys().cloned());
    }
    let mut bodies = vec![];
    for module in &modules {
        match native_file(root, &format!("{directory}/deltas/{module}.md")) {
            Ok(body) => bodies.push((module.clone(), body)),
            Err(reason) => return Deltas::Unverifiable(reason),
        }
    }
    let no_deltas = bodies.iter().all(|(_, body)| body.is_none());
    let Some(approved) = approved else {
        return if no_spec && no_deltas {
            Deltas::NoSpec
        } else {
            Deltas::Unrecorded(format!(
                "the definition approval in {ledger_path} records no approved_delta_digests"
            ))
        };
    };
    if no_spec && no_deltas && approved.is_empty() {
        return Deltas::NoSpec;
    }
    let mut changed = vec![];
    let mut unchanged = vec![];
    for (module, body) in bodies {
        match (approved.get(&module), body) {
            (Some(digest), Some(body)) if *digest == delta_digest(&module, &body) => {
                unchanged.push(module)
            }
            (Some(_), Some(_)) => changed.push(format!("{module} (edited)")),
            (Some(_), None) => changed.push(format!("{module} (deleted)")),
            (None, Some(_)) => changed.push(format!("{module} (not in the approval)")),
            (None, None) if no_spec => {}
            (None, None) => changed.push(format!("{module} (no approved delta)")),
        }
    }
    if changed.is_empty() {
        if unchanged.is_empty() {
            unchanged.push("no modules".into());
        }
        Deltas::Unchanged(unchanged)
    } else {
        Deltas::Changed(changed)
    }
}

/// The requirement IDs that the delta of `change` for `module` adds or modifies, taken
/// from the same bytes whose digest matches the latest definition approval; this read
/// makes no native read, so it cannot know the current definition digest that picks
/// the effective approval (BUG-0020 covers the guard, which has it). A module
/// outside the approval's `approved_delta_digests` resolves nothing, so an extra delta
/// file cannot satisfy a link (REQ-cli-009).
pub(super) fn delta_requirements(
    root: &Path,
    change: &str,
    module: &str,
) -> std::result::Result<BTreeSet<String>, String> {
    let not_approved =
        || format!("its {module} delta is not among the change's verified approved deltas");
    let digest = approved_digests(root, change, None)?
        .and_then(|approved| approved.get(module).cloned())
        .ok_or_else(not_approved)?;
    let relative = format!(".specsync/changes/{change}/deltas/{module}.md");
    let Some(bytes) = native_file(root, &relative)? else {
        return Err(format!(
            "refused:native-delta-changed: {relative} (deleted)"
        ));
    };
    if delta_digest(module, &bytes) != digest {
        return Err(format!("refused:native-delta-changed: {relative} (edited)"));
    }
    let text = String::from_utf8(bytes).map_err(|_| format!("{relative} is not UTF-8"))?;
    Ok(added_or_modified(&text))
}

/// The requirement IDs a delta's `ADDED` and `MODIFIED` sections hold.
pub(super) fn added_or_modified(text: &str) -> BTreeSet<String> {
    let (mut ids, modified) = added_and_modified(text);
    ids.extend(modified);
    ids
}

/// The requirement IDs a delta's `ADDED` section holds, and those its `MODIFIED` section
/// holds, apart, so each can be said as such (REQ-cli-061).
pub(super) fn added_and_modified(text: &str) -> (BTreeSet<String>, BTreeSet<String>) {
    let mut section = "";
    let (mut added, mut modified) = (BTreeSet::new(), BTreeSet::new());
    for line in text.lines().map(str::trim_end) {
        if let Some(heading) = line.strip_prefix("## ") {
            section = heading.trim();
        } else if let Some(rest) = line.strip_prefix("### REQUIREMENT ")
            && let Some(id) = rest.split_whitespace().next()
        {
            // SpecSync's canonical semantic-delta headings are `## Added` /
            // `## Modified` / `## Removed` (docs/HLD.md:882); the older
            // all-caps spelling stays accepted (REQ-cli-073).
            let canonical =
                section.eq_ignore_ascii_case("added") || section.eq_ignore_ascii_case("modified");
            if canonical {
                if section.eq_ignore_ascii_case("added") {
                    added.insert(id.to_string());
                } else {
                    modified.insert(id.to_string());
                }
            }
        }
    }
    (added, modified)
}

/// Whether a delta of `change` in its workspace adds or modifies a requirement, so the
/// accept step materializes the requirement text before the cases that link it run
/// (F4). A delta that cannot be read counts as one that does, so the materializing check
/// is named rather than skipped.
fn deltas_add_or_modify(root: &Path, change: &str) -> bool {
    let relative = format!(".specsync/changes/{change}/deltas");
    let Ok(entries) = local_path(root, &relative).and_then(|dir| Ok(std::fs::read_dir(dir)?))
    else {
        return false;
    };
    entries.flatten().any(|entry| {
        let name = entry.file_name().to_string_lossy().into_owned();
        name.ends_with(".md")
            && match native_file(root, &format!("{relative}/{name}")) {
                Ok(Some(bytes)) => {
                    !String::from_utf8(bytes).is_ok_and(|text| added_or_modified(&text).is_empty())
                }
                Ok(None) => false,
                Err(_) => true,
            }
    })
}

/// The build gate's native checks for `change`, which a case link to a requirement only
/// its approved delta holds must pass (REQ-cli-009, REQ-cli-022).
pub(super) fn approved_change_gate(root: &Path, change: &str, state: &str, value: &Value) -> Gate {
    native_gate(
        root,
        change,
        "Linking a requirement from the approved delta",
        Prerequisite::Approved,
        state,
        value,
        &status_command(Some(change)),
    )
}

/// The approved-delta result for a report, or why it was not checked.
pub(super) fn delta_summary(root: &Path, change: Option<&str>, state: &NativeState) -> String {
    let (Some(change), NativeState::State(state, value)) = (change, state) else {
        return match state {
            NativeState::State(..) | NativeState::NoChange => {
                "not checked: no native change recorded".into()
            }
            NativeState::Unknown(_) => "not checked: native state unknown".into(),
            NativeState::NotConfigured => "not checked: no native lifecycle".into(),
            // `specsync init` leaves SDD off; say how to turn the lifecycle on (issue #40).
            NativeState::Disabled => {
                "not checked: native SDD is disabled; run `specsync change adopt` to gate stages"
                    .into()
            }
            NativeState::PolicyInvalid(_) => "not checked: SDD policy invalid".into(),
        };
    };
    if !BUILD_STATES.contains(&state.as_str()) {
        return format!("not checked: native state {state}");
    }
    if value
        .pointer("/summary/approval_valid")
        .and_then(Value::as_bool)
        != Some(true)
    {
        return "not checked: approval_valid is not true".into();
    }
    match approved_deltas(root, change, value) {
        Deltas::Unchanged(modules) => format!("unchanged: {}", modules.join(", ")),
        Deltas::NoSpec => "no semantic deltas (no_spec_change)".into(),
        Deltas::Changed(modules) => format!("changed: {}", modules.join(", ")),
        Deltas::Unverifiable(reason) | Deltas::Unrecorded(reason) => {
            format!("unverifiable: {reason}")
        }
    }
}

/// The main stage a forward move from `current` reaches, if any.
pub(super) fn next_main(current: &str) -> Option<&'static str> {
    if current == "release" {
        return Some("done");
    }
    ORDER.get(position(current)? + 1).copied()
}

/// The next valid action with its reason and, when one applies, the command to run.
pub(super) struct Action {
    pub(super) action: String,
    pub(super) reason: String,
    pub(super) command: Option<String>,
}

/// The new-cycle steps, shared by the done stage and an archive left behind at an
/// earlier main stage, so the wording cannot drift.
const NEW_CYCLE_STEPS: &str = "Start a new cycle: chough stage reset --to intent --reason \"<why>\" (or --to plan when the approved intent already covers the new work)";
const NEW_CYCLE_CHANGE: &str = "chough change new \"<outcome>\" --spec <module> --path <path>";
const NEW_CYCLE_RECORD: &str =
    "chough checkpoint --native-change <id> --next-action \"<next step>\"";

/// Open SpecSync changes: a directory under `.specsync/changes/` that holds
/// `state.json`, named with a change id. Sorted, so the choice is stable.
fn open_change_ids(root: &Path) -> Vec<String> {
    let mut ids = vec![];
    let Ok(entries) = std::fs::read_dir(root.join(".specsync/changes")) else {
        return ids;
    };
    for entry in entries.flatten() {
        let Some(name) = entry.file_name().to_str().map(str::to_string) else {
            continue;
        };
        if crate::records::valid_change_id(&name) && entry.path().join("state.json").is_file() {
            ids.push(name);
        }
    }
    ids.sort();
    ids
}

/// The full new cycle after a native change: reset, a new native change, record it.
fn new_cycle() -> String {
    format!("{NEW_CYCLE_STEPS}, then {NEW_CYCLE_CHANGE}, then {NEW_CYCLE_RECORD}.")
}

/// After done the session is archived into its story (REQ-history-006), so the next
/// piece of work starts a new session, not a reset (REQ-cli-021, corrected in the
/// plan's Delta corrections).
const NEXT_SESSION: &str = "chough session new <key> --objective \"<outcome>\"";

/// The next piece of work after done: a new session, then, with a native lifecycle, a
/// new native change recorded in it.
fn next_work(native: bool) -> String {
    if native {
        format!(
            "Start the next piece of work in a new session: {NEXT_SESSION}, then {NEW_CYCLE_CHANGE}, then {NEW_CYCLE_RECORD}."
        )
    } else {
        format!(
            "Start the next piece of work in a new session: {NEXT_SESSION}, then chough checkpoint --next-action \"<next step>\"."
        )
    }
}

/// The terminal evidence validity a native status response reports.
fn terminal_validity(state: &NativeState) -> &str {
    match state {
        NativeState::State(_, value) => value
            .pointer("/summary/terminal_evidence/validity")
            .and_then(Value::as_str)
            .unwrap_or("not reported"),
        _ => "not reported",
    }
}

/// Whether the recorded native change is archived with terminal evidence that the done
/// gate accepts, the same test `done_action` uses.
fn archived_and_authenticated(root: &Path, session: &Checkpoint, state: &NativeState) -> bool {
    matches!(state, NativeState::State(name, _) if name == "archived")
        && gate_for_state(root, session, "done", state.clone()).is_some_and(|gate| gate.allowed)
}

/// Whether the latest stage transition is a reset, which starts the new cycle: the
/// checkpoint still names the archived change until a new one is recorded, and the
/// reset's own next action applies. Gate records start no stage segment and are
/// skipped; a missing log reads as no reset, and an unreadable legacy log or one too
/// large to read whole is unknown (`Err`).
fn reached_by_reset(
    root: &Path,
    history: Option<&crate::history::HistoryRead>,
) -> Result<bool, String> {
    if let Some(read) = history {
        return Ok(read
            .records
            .iter()
            .rev()
            .filter_map(|value| value["kind"].as_str())
            .find(|kind| STAGE_KINDS.contains(kind))
            .is_some_and(|kind| kind == "reset"));
    }
    let _ = root;
    Ok(false)
}

/// When the newest reset was recorded, if the transition log names one; an unreadable
/// legacy log or one too large to read whole is unknown (`Err`).
fn latest_reset_at(
    root: &Path,
    history: Option<&crate::history::HistoryRead>,
) -> Result<Option<u64>, String> {
    // The newest reset by recorded time, not the last appended: merged logs can hold
    // resets out of order. When any reset's time cannot be read, none is trusted and
    // only the reached-by-reset test applies.
    fn newest<'a>(records: impl Iterator<Item = &'a Value>) -> Option<u64> {
        let mut newest = None;
        for record in records {
            if record.get("kind").and_then(Value::as_str) != Some("reset") {
                continue;
            }
            let at = record.get("at_unix_seconds").and_then(Value::as_u64)?;
            newest = newest.max(Some(at));
        }
        newest
    }
    let _ = root;
    Ok(history.and_then(|read| newest(read.records.iter())))
}

/// Whether the recorded archived change belongs to the cycle before the latest reset:
/// the latest stage transition is that reset, or the change's recorded finalization is
/// no later than it (REQ-cli-021). Without both times only the first test applies.
///
/// With event history the current cycle is read whole, by its own walk bounded by the
/// cycle's capacity (4096 events, 16 MiB), not by the recent window `next` shows: a
/// reset starts a new cycle as its root event, so a reset followed by more than 128
/// events is still found. When that walk is partial the answer is unknown (`Err`, with
/// why), never inferred from an omitted event.
fn previous_cycle(
    root: &Path,
    session: &Checkpoint,
    history: Option<&crate::history::HistoryRead>,
) -> Result<bool, String> {
    let finalized = session
        .native_change
        .as_deref()
        .and_then(|change| crate::library::finalized_at(root, change));
    let (reached, reset_at) = match history {
        Some(_) => {
            let cycle = crate::history::selected(
                session,
                crate::history::CYCLE_EVENTS,
                crate::history::CYCLE_BYTES,
                true,
            );
            if !cycle.partial.is_empty() {
                return Err(cycle.partial.join("; "));
            }
            (
                reached_by_reset(root, Some(&cycle))?,
                latest_reset_at(root, Some(&cycle))?,
            )
        }
        None => (reached_by_reset(root, None)?, latest_reset_at(root, None)?),
    };
    Ok(reached
        || finalized
            .zip(reset_at)
            .is_some_and(|(finalized, reset)| reset >= finalized))
}

/// The gate for the next main stage and the next valid action, both evaluated on one
/// native state, so `next` and `status` report the same decision (REQ-cli-021).
pub(super) fn assess(
    root: &Path,
    session: &Checkpoint,
    state: &NativeState,
    blocking: &[String],
    unrelated: &[String],
    history: Option<&crate::history::HistoryRead>,
) -> (Option<(String, Gate)>, Action) {
    let current = session.stage.current.as_str();
    let gate = next_main(current).and_then(|to| {
        gate_for_state(root, session, to, state.clone()).map(|gate| (to.to_string(), gate))
    });
    let native_next = match state {
        NativeState::State(_, value) => value
            .pointer("/summary/next_action")
            .and_then(Value::as_str)
            .filter(|text| !text.trim().is_empty()),
        _ => None,
    };
    // Read once, and only when an archived change at a main stage needs it.
    let archived_cycle = std::cell::OnceCell::new();
    let archived_cycle = || {
        archived_cycle
            .get_or_init(|| {
                (is_main(current) && archived_and_authenticated(root, session, state))
                    .then(|| previous_cycle(root, session, history))
            })
            .clone()
    };
    // Read once, and only at test, where the unlinked-failure refusal and the check that
    // every referenced case's latest run passed both need the open sessions' entries,
    // and at accept, where a referenced case's latest run that is not current is rerun
    // before the review gate (F4).
    let observations = std::cell::OnceCell::new();
    let observations = || {
        observations
            .get_or_init(|| evidence::load_all(root).ok())
            .as_deref()
    };
    let action = if session.stage.status == "paused" {
        Action {
            action: format!(
                "The {current} stage is paused. Check native state and freshness, then `chough stage resume`."
            ),
            reason: "A paused stage keeps its scope, preferences and gates; native state may have changed meanwhile.".into(),
            command: Some("chough stage resume".into()),
        }
    } else if let holding @ [_, ..] = session
        .awaiting_human
        .iter()
        .filter(|gate| crate::session_md::gate(session, gate).holds == current)
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        // REQ-cli-030: only a gate holding the current stage waits here; a gate holding
        // a later stage is listed and waits there (#237).
        let review = holding.iter().any(|gate| {
            crate::checkpoint::effective_drives(root, session, gate)
                .unwrap_or_else(|_| crate::session_md::gate(session, gate).drives())
                == crate::humans::Drives::Review
        });
        Action {
            action: format!(
                "Waiting for a human decision: {}. Do not decide it for them; continue only independent work within scope. When they decide, record their words with `{CLOSE_GATE_COMMAND}`{}. `chough stage advance` and `chough stage skip` are refused until it is closed.",
                holding.join("; "),
                match (review, session.native_change.as_deref()) {
                    (true, Some(id)) if current == "accept" => format!(
                        ", with --verdict block not to ship; to ship, `chough change ship {id} --close-gate \"<gate>\"` with the relay instead"
                    ),
                    (true, _) => ", adding their verdict as --verdict pass or --verdict block for a review, which runs the review as them".into(),
                    _ => String::new(),
                }
            ),
            reason: "Only a person can close these gates.".into(),
            command: None,
        }
    } else if !blocking.is_empty() && matches!(current, "test" | "accept") {
        // s1-F1: a bug already at fix-pending-verification is waiting for a passing
        // rerun and `bug update --status verified`, not another trip to build. A bug
        // that still needs a fix keeps the way back. Leaving test stays refused until
        // the bug is closed (REQ-cli-054).
        let pending = crate::bugs::fix_pending_among(root, blocking).unwrap_or_default();
        let needs_fix: Vec<&String> = blocking
            .iter()
            .filter(|id| !pending.iter().any(|pending| pending == *id))
            .collect();
        if needs_fix.is_empty() {
            let command = match pending.as_slice() {
                [id] => format!("chough bug update {id} --status verified"),
                _ => "chough bug update <id> --status verified".into(),
            };
            Action {
                action: format!(
                    "Acceptance-blocking bugs are fixed and waiting for verification ({}). Rerun the affected cases if the latest run has not passed, then mark each verified with `{command}` once a later run passes. Do not go back to build.",
                    pending.join(", ")
                ),
                reason: "A fix-pending bug is waiting to be verified, not sent back to build."
                    .into(),
                command: Some(command),
            }
        } else {
            Action {
                action: format!(
                    "Acceptance-blocking bugs are open ({}); go back to build and retest the affected cases.",
                    needs_fix
                        .iter()
                        .map(|id| id.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                reason: "Acceptance waits for every blocking bug related to this session to be verified or rescoped.".into(),
                command: Some("chough stage back --to build --reason \"<why>\"".into()),
            }
        }
    } else if let Some(refusal) = (current == "test")
        .then(|| {
            observations().and_then(|all| unlinked_failure_in(root, session, all).ok().flatten())
        })
        .flatten()
    {
        Action {
            action: format!("Leaving test is refused (refused:unlinked-failure): {refusal}"),
            // FLOW-7, LIFE-5.
            reason: "A failing case stays failed until it passes or a bug records the failure."
                .into(),
            command: Some("chough bug add ... --observation <id>".into()),
        }
    } else if current == "done" {
        done_action(root, session, state, native_next)
    } else if archived_cycle() == Some(Ok(false)) {
        archived_action(session, state, native_next)
    } else if let Some(Err(why)) = archived_cycle() {
        // Neither cycle can be established: say so rather than guess either way.
        Action {
            action: format!(
                "Unknown whether native change {} belongs to this cycle: the current cycle's history cannot be read whole ({why}). Check `chough history show`, then reset for a new cycle or record this cycle's native change.",
                session.native_change.as_deref().unwrap_or("the native change")
            ),
            reason: "The reset that began this cycle is not in readable history, so the archived change is neither assumed closed with this cycle nor assumed to be the previous one's.".into(),
            command: Some("chough history show".into()),
        }
    } else if current == "intent" && session.references.criteria.is_empty() && fresh(session) {
        // #76: a fresh agent right after init starts from the human's intent.
        Action {
            action: "Capture or read the intent: run `hi check` to see the human-intent criteria and their state, then `chough context` for this session's bounded context, and reference the criteria the work covers with `chough checkpoint --criterion <id>`.".into(),
            reason: "No criteria are referenced yet; the work starts from the human's intent in HI.".into(),
            command: Some("hi check".into()),
        }
    } else if current == "accept"
        && matches!(state, NativeState::State(name, _) if name == "verifying")
    {
        // #76: at accept the human reviews; an agent never reviews for them.
        let id = session.native_change.as_deref().unwrap_or("<id>");
        let open_review = session.awaiting_human.iter().find(|gate| {
            crate::checkpoint::effective_drives(root, session, gate)
                .unwrap_or_else(|_| crate::session_md::gate(session, gate).drives())
                == crate::humans::Drives::Review
        });
        // REQ-records-014: while SpecSync's verification counts Chough's records, the
        // gate is committed and the change checked again before the ship.
        let exclusions = crate::doctor::exclusions(root);
        let commit_first = !exclusions.no_policy && !exclusions.in_force();
        // REQ-cli-021 (F4): the review is never opened on runs that are not current, as
        // the runs are after the first check materializes the requirement text.
        let reruns = if open_review.is_some() {
            vec![]
        } else {
            rerun_commands(root, session, observations())
        };
        let rerun_first = if reruns.is_empty() {
            String::new()
        } else {
            format!(
                " First rerun each referenced case whose latest run is not current: {}.",
                quoted_list(&reruns)
            )
        };
        Action {
            action: format!(
                "The human reviews next.{rerun_first}{} Show them `chough gate list`. Not to ship: `chough checkpoint --close-gate \"<gate>\"`, the relay and `--verdict block`. To ship: {}.",
                if open_review.is_some() {
                    String::new()
                } else if commit_first {
                    format!(
                        " Open the review gate: `chough checkpoint --awaiting-human \"Implementation review of {id}\" --holds accept --drives review`; then commit the gate and run `chough change check {id}` again before the ship, since SpecSync's verification counts Chough's records here."
                    )
                } else {
                    format!(
                        " Open the review gate: `chough checkpoint --awaiting-human \"Implementation review of {id}\" --holds accept --drives review`."
                    )
                },
                ship_command(id)
            ),
            // FLOW-10.
            reason: "Native change is verifying: only the human's review and the ship remain, and an agent's review never stands in for theirs.".into(),
            command: Some(match (open_review, reruns.first()) {
                (Some(_), _) => "chough gate list".into(),
                (None, Some(rerun)) => rerun.clone(),
                (None, None) => format!(
                    "chough checkpoint --awaiting-human \"Implementation review of {id}\" --holds accept --drives review"
                ),
            }),
        }
    } else if current == "accept"
        && let NativeState::State(name, _) = state
        && matches!(name.as_str(), "approved" | "implementing")
    {
        // F4: before the human's review, the accept step's preparation, in its order;
        // never the refused move into done or a bare native status read.
        let id = session.native_change.as_deref().unwrap_or("<id>");
        let materialize = deltas_add_or_modify(root, id);
        let cases = "chough cases run <case-id> --environment <env>";
        let gate = format!(
            "chough checkpoint --awaiting-human \"Implementation review of {id}\" --holds accept --drives review"
        );
        // REQ-cli-021 (F4): a referenced case whose latest run is not current is rerun
        // by name before the review gate; once every referenced case's latest run passed
        // and is current, the review gate is next.
        let reruns = rerun_commands(root, session, observations());
        let cases_ready =
            reruns.is_empty() && observations().is_some_and(|all| every_case_passed(session, all));
        let cases_step = if !reruns.is_empty() {
            format!(
                "rerun each referenced case whose latest run is not current, {}",
                quoted_list(&reruns)
            )
        } else if cases_ready {
            "the referenced cases' latest runs passed and are current".to_string()
        } else {
            format!("run the affected cases with `{cases}`")
        };
        Action {
            action: format!(
                "Prepare the human's review, in order: {}{cases_step}; open the review gate with `{gate}`; commit the source with Chough's records; then run `chough change check {id}`. The human reviews after that.",
                if materialize {
                    format!(
                        "run `chough change check {id} --no-commit` first, so the requirement text the cases link is materialized; "
                    )
                } else {
                    String::new()
                }
            ),
            reason: format!(
                "Native change is {name}: the human's review comes next, once the cases ran, the review gate is open and the committed work is checked."
            ),
            command: Some(if materialize {
                format!("chough change check {id} --no-commit")
            } else if let Some(rerun) = reruns.first() {
                rerun.clone()
            } else if cases_ready {
                gate.clone()
            } else {
                cases.into()
            }),
        }
    } else if current == "plan" && native_next.is_some_and(names_native_approval) {
        // REQ-cli-021 (t38j): the definition waits for its approval, which is the human's
        // decision at the scope gate; SpecSync's own `specsync change approve <id>
        // --actor <name>` is never passed on, so no agent approves its own scope.
        let id = session.native_change.as_deref().unwrap_or("<id>");
        let open = format!(
            "chough checkpoint --awaiting-human \"Approve the scope of {id}\" --drives approve"
        );
        Action {
            action: format!(
                "The human approves the scope next. Open the scope gate: `{open}`, and show them `chough gate list`. When they decide, record their words with `{CLOSE_GATE_COMMAND}`, which runs the approval as them. Do not approve it yourself."
            ),
            // FLOW-23.
            reason: "Native change is a complete draft waiting for its definition approval, which only the human gives.".into(),
            command: Some(open),
        }
    } else if let Some((to, gate)) = gate.as_ref().filter(|(_, gate)| !gate.allowed) {
        if archived_cycle() == Some(Ok(true)) {
            // The archive is the previous cycle's: keep the reset's guidance and name
            // the new native change, not the archived refusal or another reset.
            Action {
                action: continue_action(current, &session.next_action),
                reason: format!(
                    "Native change {} is archived from before the latest reset, so it belongs to the previous cycle; reaching {to} needs this cycle's new native change ({}).",
                    session
                        .native_change
                        .as_deref()
                        .unwrap_or("the native change"),
                    gate.label
                ),
                command: Some(NEW_CYCLE_CHANGE.into()),
            }
        } else {
            // lead-F7: after `chough change new` the workspace exists and the session
            // still has no native change. Creating another change fails. Record the
            // open one. With none open, the command stays `NEW_CYCLE_CHANGE`, the chough wrapper.
            let open = (gate.label == "refused:no-native-change").then(|| open_change_ids(root));
            let (detail, command) = match open.as_deref() {
                Some([]) => (
                    action_detail(&gate.detail).to_string(),
                    NEW_CYCLE_CHANGE.into(),
                ),
                Some([id]) => (
                    format!(
                        "native change {id} already exists. Record it with `chough checkpoint --native-change {id}`. Do not run specsync change new again. When this work needs none, record why with `chough checkpoint --no-native-change \"<reason>\"`."
                    ),
                    format!("chough checkpoint --native-change {id}"),
                ),
                Some(many) => (
                    format!(
                        "open native changes already exist ({}). Record the one this session is for with `chough checkpoint --native-change <id>`. Do not run specsync change new again.",
                        many.join(", ")
                    ),
                    "chough checkpoint --native-change <id>".into(),
                ),
                None => (
                    action_detail(&gate.detail).to_string(),
                    status_command(session.native_change.as_deref()),
                ),
            };
            Action {
                action: format!("Gate not open ({}): {detail}", gate.label),
                reason: format!("Native state does not allow reaching {to} yet."),
                command: Some(command),
            }
        }
    } else if current == "plan" {
        // REQ-cli-078 (DISC-1): the fork seam question, copied verbatim from the
        // workflow skill's Fork section
        // (.agents/skills/chough-workflow/references/plan.md, "## Fork"), with a
        // pointer to it. Advisory only: the action stays the lifecycle move, and no
        // gate reads or refuses on the question. #388: a session no native change can
        // apply to gets the plan step and its Run: line as well.
        let plain = change_stage_action(
            session,
            crate::checkpoint::native_applies(root, session).unwrap_or(true),
        );
        Action {
            action: plain.as_ref().map_or_else(
                || continue_action(current, &session.next_action),
                |plain| plain.action.clone(),
            ),
            reason: format!(
                "No gate, human decision or blocking bug stops the current stage. Advisory: {FORK_SEAM_QUESTION} If it can, one manager spawns two workers and each reports into the manager's checkout; the Fork section of `.agents/skills/chough-workflow/references/plan.md` is the source of truth, and no gate reads this line."
            ),
            command: plain.and_then(|plain| plain.command),
        }
    } else if current == "test" {
        // F7: the checkpoint's own next action is a sentence of its own.
        // t38n F1: `Continue test`, which a move leaves in place of a gate close's next
        // action, adds nothing to the action's own `Continue test`.
        let next = if session.next_action.trim() == "Continue test" {
            String::new()
        } else {
            sentence(&session.next_action)
        };
        // REQ-cli-077: the evidence gate next advertises is the gate the advance
        // enforces at test -> accept; both paths read this one coverage check.
        let coverage = session
            .native_change
            .as_deref()
            .map(|change| test_coverage(root, session, change))
            .unwrap_or(TestCoverage::NoRequirements);
        let cases_passed = observations().is_some_and(|all| every_case_passed(session, all));
        // REQ-cli-077: the gate next advertises is the gate the advance enforces, so
        // uncovered requirements are advertised whether or not the referenced cases
        // passed: forward_step refuses on Uncovered regardless of them.
        let uncovered = match &coverage {
            TestCoverage::Uncovered(ids) => Some(ids.clone()),
            _ => None,
        };
        // #384 (s1-F12 part b): the required lane is read as `fledge lanes run <lane>`
        // and `pref set` now guarantees fledge.toml defines it (src/prefs.rs), so the
        // test-stage advice can name a command that runs.
        let lane_hint = match prefs::effective(root, "required-lane") {
            Ok((lane, _)) if !lane.trim().is_empty() => format!(
                " The project's required lane is `{}`: `fledge lanes run {}`.",
                lane.trim(),
                lane.trim()
            ),
            _ => String::new(),
        };
        if let Some(ids) = uncovered {
            // REQ-cli-038 (FLOW-15): native verification alone is not test evidence.
            // #76: name how to select and run the cases, and record a failure as a bug.
            // REQ-cli-077: name the requirements as the advance's refusal will.
            Action {
                action: format!(
                    "Continue test: {next}Select the cases this change affects with `chough cases select --requirement <id>` (or --criterion, --path), run each with `chough cases run <case-id> --environment <env>`, and record a failed run with `chough bug add`.{lane_hint}"
                ),
                reason: format!(
                    "Recorded test evidence is needed before accept: run the affected cases or record a manual result with `chough evidence add`; native verification is not product proof. Uncovered: {}.",
                    ids.join(", ")
                ),
                command: Some("chough cases run <case-id> --environment <env>".into()),
            }
        } else if !cases_passed && matches!(coverage, TestCoverage::Covered) {
            // REQ-cli-077: the coverage holds, so the advance is not held for
            // evidence; say so rather than advertise a gate that does not refuse.
            Action {
                action: format!(
                    "Continue test: {next}The change's requirements are covered: a passed verification names a commit for the change, or the recorded evidence rows name every linked requirement, so `chough stage advance` is not held for evidence."
                ),
                reason: "The evidence gate is covered, so the advance is not held for evidence."
                    .into(),
                command: Some("chough stage advance".into()),
            }
        } else if !cases_passed {
            // REQ-cli-038 (FLOW-15): native verification alone is not test evidence.
            // #76: name how to select and run the cases, and record a failure as a bug.
            // The change links no requirements, so the gate has nothing to name and
            // the advice stands as it was. A session with no native change recorded has
            // no change to affect, so the advice names the work (live dogfood,
            // 2026-12-17).
            let subject = if session.native_change.is_none() {
                "work"
            } else {
                "change"
            };
            Action {
                action: format!(
                    "Continue test: {next}Select the cases this {subject} affects with `chough cases select --requirement <id>` (or --criterion, --path), run each with `chough cases run <case-id> --environment <env>`, and record a failed run with `chough bug add`.{lane_hint}"
                ),
                reason: "Recorded test evidence is needed before accept: run the affected cases or record a manual result with `chough evidence add`; native verification is not product proof.".into(),
                command: Some("chough cases run <case-id> --environment <env>".into()),
            }
        } else {
            // F7 (REQ-cli-021): blocking bugs related to this session were handled above.
            let aside = if unrelated.is_empty() {
                "no blocking bug related to this session is open".to_string()
            } else {
                format!(
                    "blocking bugs not related to this session ({}) do not block it",
                    unrelated.join(", ")
                )
            };
            // #388: with no case referenced, the passing observation is what counted.
            let (passed, because) = if session.references.cases.is_empty() {
                (
                    "The checkpoint's latest recorded observation passed",
                    "The checkpoint's latest recorded observation passed",
                )
            } else {
                (
                    "Every referenced case's latest run passed",
                    "Each case the checkpoint references passed on its latest run",
                )
            };
            Action {
                action: format!(
                    "Continue test: {next}{passed} and {aside}, so move to accept with `chough stage advance`."
                ),
                reason: format!("{because}, and {aside}."),
                command: Some("chough stage advance".into()),
            }
        }
    } else if let Some(action) = change_stage_action(
        session,
        crate::checkpoint::native_applies(root, session).unwrap_or(true),
    ) {
        action
    } else {
        Action {
            action: continue_action(current, &session.next_action),
            reason: "No gate, human decision or blocking bug stops the current stage; this is the checkpoint's next action.".into(),
            command: None,
        }
    };
    (gate, action)
}

/// In stage done: a closed cycle recommends a new one; an archive that does not
/// authenticate keeps its gate refusal.
fn done_action(
    root: &Path,
    session: &Checkpoint,
    state: &NativeState,
    native_next: Option<&str>,
) -> Action {
    let check_first = native_next
        .map(|text| format!(" Native next action, check it first: {text}."))
        .unwrap_or_default();
    // A closed cycle's next piece of work starts in a new session, unless the move into
    // done kept this session open; then next names what closes it (REQ-cli-021).
    let closed = |action: String, reason: String| {
        kept_open_action(root, session).unwrap_or(Action {
            action,
            reason: format!("{reason}{check_first}"),
            command: Some(NEXT_SESSION.into()),
        })
    };
    let done = gate_for_state(root, session, "done", state.clone());
    match (state, done) {
        (NativeState::NotConfigured | NativeState::Disabled, _) => closed(
            next_work(false),
            "The cycle is closed; no native lifecycle gates it.".into(),
        ),
        (NativeState::NoChange, _) => closed(
            next_work(true),
            "No native change is recorded for this cycle, so it is closed.".into(),
        ),
        (NativeState::State(..), Some(gate)) if gate.allowed => closed(
            next_work(true),
            format!(
                "The cycle for {} is closed: native state archived, terminal evidence {}.",
                session
                    .native_change
                    .as_deref()
                    .unwrap_or("the native change"),
                terminal_validity(state)
            ),
        ),
        (_, Some(gate)) => Action {
            action: format!(
                "Gate not open ({}): {}",
                gate.label,
                action_detail(&gate.detail)
            ),
            reason: "Stage done needs an archived change whose terminal evidence authenticates."
                .into(),
            command: Some(status_command(session.native_change.as_deref())),
        },
        (_, None) => Action {
            action: continue_action("done", &session.next_action),
            reason: "Stage done has no native prerequisite here.".into(),
            command: None,
        },
    }
}

/// At intent to accept, a recorded native change that is archived with authenticated
/// terminal evidence closes this cycle's work: name the archive and the new cycle, after
/// recording done first at accept (accept.md's documented close after finalize).
fn archived_action(session: &Checkpoint, state: &NativeState, native_next: Option<&str>) -> Action {
    let current = session.stage.current.as_str();
    let change = session
        .native_change
        .as_deref()
        .unwrap_or("the native change");
    let at_accept = current == "accept";
    let record_done = if at_accept {
        "Record done first: chough stage advance (accept to done is allowed), which archives this session. Then: "
    } else {
        ""
    };
    // #460: a session left behind at an earlier stage is finished, not reset: the stages
    // it never walked are recorded, and the session archives the way done does.
    let finish_first = if at_accept {
        ""
    } else {
        "Finish this session first: chough session finish archives it, recording the stages it never walked. Then: "
    };
    let check_first = native_next
        .map(|text| format!(" Native next action, check it first: {text}."))
        .unwrap_or_default();
    // The action has fixed text, so it stays within the 512-byte cut of `chough next`
    // whatever the change ID; the ID goes in the reason.
    Action {
        action: format!(
            "The recorded native change is archived while the checkpoint is at {current}, so this cycle's work is closed. {record_done}{finish_first}{}",
            if at_accept {
                next_work(true)
            } else {
                new_cycle()
            }
        ),
        reason: format!(
            "Native change {change} is archived while the checkpoint is at {current}, with terminal evidence {}; continuing {current} would work on a closed change.{check_first}",
            terminal_validity(state)
        ),
        command: Some(if at_accept {
            "chough stage advance".into()
        } else {
            "chough session finish".into()
        }),
    }
}

fn refresh_note(stage: &str) -> &'static str {
    match stage {
        "intent" => "intent: HI criteria and FRD; append new criteria, never rewrite approved ones",
        "design" => {
            "design: canonical prototype and companion; their human approval covers the old version"
        }
        "plan" => "plan: native definition; scope or contract changes need native reapproval",
        "build" => "build: implementation against the current definition",
        "test" => "test: rerun affected cases; earlier observations may be stale",
        "accept" => "accept: native verification and the human implementation review",
        _ => "done: closeout",
    }
}

fn log_transition(
    root: &Path,
    session: &mut Checkpoint,
    kind: &str,
    route: (&str, &str),
    reason: Option<&str>,
    gate: Option<&str>,
    refresh: Vec<String>,
) -> Result<()> {
    log_transition_at(
        root, session, kind, route, reason, gate, refresh, None, None,
    )
}

#[allow(clippy::too_many_arguments)]
fn log_transition_at(
    root: &Path,
    session: &mut Checkpoint,
    kind: &str,
    route: (&str, &str),
    reason: Option<&str>,
    gate: Option<&str>,
    refresh: Vec<String>,
    backfill: Option<(u64, Backfill)>,
    relayed_by: Option<RelayedBy>,
) -> Result<()> {
    let (from, to) = route;
    let (at, backfill) = match backfill {
        Some((at, backfill)) => (at, Some(backfill)),
        None => (now()?, None),
    };
    let transition = Transition {
        schema_version: 1,
        at_unix_seconds: at,
        kind: kind.into(),
        from: from.into(),
        to: to.into(),
        reason: reason.map(str::to_string),
        gate: gate.map(str::to_string),
        revision: head_revision(root),
        refresh,
        backfill,
        relayed_by,
        direct_write: None,
        actor: None,
        holds: None,
        drives: None,
        corrects: None,
        withdrawn: None,
    };
    validate_records(&transition)?;
    // REQ-cli-060 (DRIVE-21): a stage move, and a gate close with a relayed decision
    // (REQ-cli-050, REQ-cli-059, REQ-cli-061), first records the direct lifecycle
    // writes found since the baseline, in the stage it leaves or holds, so the story
    // reads in the order the writes happened (F9). A withdrawn gate records none.
    if STAGE_KINDS.contains(&kind) || (kind == GATE_CLOSED && transition.relayed_by.is_some()) {
        for write in crate::direct_writes::to_record(root, session.native_change.as_deref()) {
            let event = Transition {
                schema_version: 1,
                at_unix_seconds: transition.at_unix_seconds,
                kind: DIRECT_WRITE.into(),
                from: from.into(),
                to: from.into(),
                reason: Some(crate::direct_writes::text(&write)),
                gate: None,
                revision: transition.revision.clone(),
                refresh: vec![],
                backfill: None,
                relayed_by: None,
                direct_write: Some(write),
                actor: None,
                holds: None,
                drives: None,
                corrects: None,
                withdrawn: None,
            };
            validate_records(&event)?;
            append_transition(root, session, event)?;
        }
    }
    // REQ-cli-021 (t38n F1): a gate close's next action names the move its decision
    // allows; a move to another stage carries it out, so it is replaced with
    // `Continue <stage>` for the stage reached, as a reset replaces its own; so is the
    // `Continue <stage>` an earlier step of a batched advance left for the stage it
    // leaves. #388: a next action the agent wrote names work in the stage it was written
    // in, so a forward move (advance or skip) replaces it too; back, iterate and a
    // side-stage trip keep it.
    if STAGE_KINDS.contains(&kind)
        && from != to
        && (crate::checkpoint::is_gate_close_next_action(&session.next_action)
            || session.next_action == format!("Continue {from}")
            || (matches!(kind, "advance" | "skip") && !is_reset_next_action(&session.next_action)))
    {
        session.next_action = format!("Continue {to}");
    }
    append_transition(root, session, transition)
}

/// Append one transition to the session's history, or to the legacy log.
fn append_transition(root: &Path, session: &mut Checkpoint, transition: Transition) -> Result<()> {
    crate::history::append(root, session, transition)
}

/// Whether `next_action` is the one a reset left: Chough's guidance for the whole new
/// cycle, which forward moves keep until the agent replaces it (#388).
fn is_reset_next_action(next_action: &str) -> bool {
    next_action.starts_with("New cycle from ") && next_action.contains(" after reset: ")
}

/// Transition kinds that end the open stage segment and start the next one.
pub(super) const STAGE_KINDS: [&str; 9] = [
    "advance", "iterate", "back", "reset", "skip", "pause", "resume", "enter", "return",
];
/// A human gate was added to `awaiting_human`; it starts or ends no stage segment.
pub(super) const GATE_OPENED: &str = "gate-opened";
/// A human gate was cleared from `awaiting_human`.
pub(super) const GATE_CLOSED: &str = "gate-closed";
/// An open human gate was re-homed to another stage and step without closing
/// (REQ-cli-030, #506); it starts or ends no stage segment and no gate wait.
pub(super) const GATE_MOVED: &str = "gate-moved";

/// Append a gate record: when a gate opened or was cleared, in the current stage, with
/// the gate text as its reason. It never records who decided or what was decided.
pub(super) fn log_gate(
    root: &Path,
    session: &mut Checkpoint,
    kind: &str,
    stage: &str,
    gate: &str,
    relayed_by: Option<RelayedBy>,
) -> Result<()> {
    ensure!(
        kind == GATE_OPENED || kind == GATE_MOVED || kind == GATE_CLOSED,
        "not a gate record kind: {kind}"
    );
    log_transition_at(
        root,
        session,
        kind,
        (stage, stage),
        Some(gate),
        None,
        vec![],
        None,
        relayed_by,
    )?;
    // A gate-opened or gate-moved entry records what the gate holds and drives
    // (REQ-cli-030).
    if kind == GATE_OPENED || kind == GATE_MOVED {
        let meta = crate::session_md::gate(session, gate);
        if let Some(entry) = session.pending.last_mut() {
            entry.holds = Some(meta.holds);
            entry.drives = Some(meta.drives);
        }
    }
    Ok(())
}

pub(super) fn recent_transitions(root: &Path, count: usize) -> Result<(Vec<Value>, bool)> {
    let session = read_checkpoint(root)?;
    let read = crate::history::selected(
        &session,
        count.min(crate::history::RECENT_EVENTS),
        crate::history::RECENT_BYTES,
        true,
    );
    // An entry that is not a valid transition is refused, never shown as history.
    if let Some(invalid) = read
        .partial
        .iter()
        .find(|why| why.contains("invalid transition"))
    {
        bail!("{invalid}");
    }
    Ok((read.records, !read.partial.is_empty()))
}

/// The transitions a fresh agent may use now, as commands.
pub(super) fn valid_transitions(session: &Checkpoint) -> Vec<String> {
    let current = session.stage.current.as_str();
    if session.stage.status == "paused" {
        return vec!["chough stage resume".into()];
    }
    let mut commands = vec![];
    if is_side(current) {
        commands.push(format!(
            "chough stage return  (back to {})",
            session
                .stage
                .callers
                .last()
                .map_or("unknown", |caller| caller.stage.as_str())
        ));
    } else if current == "release" {
        commands.push(
            "chough stage advance  (release -> done)  [native gate: archived with authenticated terminal evidence]"
                .into(),
        );
    } else if let Some(index) = position(current) {
        if let Some(next) = ORDER.get(index + 1) {
            let gate = match (current, *next) {
                (_, "build") => "  [native gate: valid definition approval]",
                (_, "test" | "accept") => {
                    "  [native gate: valid approval or authenticated archive]"
                }
                ("accept", _) => "  [native gate: archived with authenticated terminal evidence]",
                _ => "",
            };
            commands.push(format!("chough stage advance  ({current} -> {next}){gate}"));
            commands.push("chough stage skip --reason <why not applicable>".into());
        } else {
            commands.push(
                "chough stage enter release --reason <request>  [needs release consent or standing preference]"
                    .into(),
            );
        }
        commands.push("chough stage iterate --note <what changed>".into());
        if index > 0 {
            commands.push(format!(
                "chough stage back --to <{}> --reason <why>",
                ORDER[..index].join("|")
            ));
        }
    }
    commands.push("chough stage reset [--to <stage>] --reason <why>".into());
    commands.push("chough stage pause --reason <why>".into());
    if session.stage.callers.len() < 4 {
        commands.push(
            "chough stage enter <bugs|validate|librarian> --reason <why>  [validate needs consent or preference]"
                .into(),
        );
    }
    commands
}

/// A stage command's report (REQ-cli-008): a move prints its short text summary by
/// default and this full JSON under `--json`; `stage show` prints the JSON either way.
fn report(root: &Path, session: &Checkpoint, applied: Option<Value>, as_json: bool) -> Result<()> {
    if let Some(applied) = applied.as_ref().filter(|_| !as_json) {
        println!("{}", move_summary(session, applied));
        return Ok(());
    }
    let (transitions, partial) = recent_transitions(root, 10)?;
    print_json(&json!({
        "schema_version": 1,
        "applied": applied,
        "stage": session.stage,
        "native_change": session.native_change,
        "awaiting_human": session.awaiting_human,
        "valid_transitions": valid_transitions(session),
        "stages": STAGES.iter().map(|(name, kind)| json!({"name": name, "kind": kind})).collect::<Vec<_>>(),
        "recent_transitions": transitions,
        "transitions_partial": partial,
        "authority": "Native SpecSync status decides lifecycle gates. Chough runs a native approval or review only when a human's decision closes a gate that drives one, as that configured human; the relayed decision it keeps is a claim, not authenticated.",
    }))
}

/// A move's short text summary (REQ-cli-008, F9): what it applied, the move, the stage
/// it reached and the checkpoint's next action, one line each, with a back or reset's
/// refresh notes and the move into done's closeout, at most 8 lines; the full report is
/// behind `--json`.
fn move_summary(session: &Checkpoint, applied: &Value) -> String {
    let one_line = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let kind = applied["kind"].as_str().unwrap_or("move");
    let mut what = format!("Applied: {kind}");
    if let Some(gate) = applied["gate"].as_str() {
        what.push_str(&format!(", gate {gate}"));
    }
    if let Some(steps) = applied["steps"].as_array().filter(|steps| steps.len() > 1) {
        what.push_str(&format!(", {} steps on one native read", steps.len()));
    }
    if let Some(commit) = applied["backfill"]["commit"].as_str() {
        what.push_str(&format!(", backfilled on commit {commit}"));
    }
    if let Some(authority) = applied["authority"].as_str() {
        what.push_str(&format!(", authority: {}", one_line(authority)));
    }
    let mut lines = vec![what];
    lines.push(match (applied["from"].as_str(), applied["to"].as_str()) {
        (Some(from), Some(to)) => format!("Move: {from} -> {to}"),
        _ => match kind {
            "iterate" => format!(
                "Move: none; {} iteration {}",
                session.stage.current, session.stage.iteration
            ),
            "pause" => format!("Move: none; {} paused", session.stage.current),
            _ => format!("Move: none; {} resumed", session.stage.current),
        },
    });
    lines.push(format!(
        "Stage: {} (iteration {}, {})",
        session.stage.current, session.stage.iteration, session.stage.status
    ));
    if let Some(refresh) = applied["refresh"]
        .as_array()
        .filter(|refresh| !refresh.is_empty())
    {
        let notes: Vec<&str> = refresh.iter().filter_map(Value::as_str).collect();
        lines.push(format!("Refresh: {}", one_line(&notes.join(". "))));
    }
    if applied["session_archive"].is_object() {
        let status = |key: &str| {
            applied[key]["status"]
                .as_str()
                .unwrap_or("not run")
                .to_string()
        };
        lines.push(format!(
            "Closeout: session archive {}, journal post {}, knowledge index {}",
            status("session_archive"),
            status("journal_post"),
            status("librarian_index")
        ));
    }
    if let Some(hint) = applied["finish_archive"].as_str() {
        lines.push(format!("Finish archive: {hint}"));
    }
    if let Some(stages) = applied["unattended"]
        .as_array()
        .filter(|stages| !stages.is_empty())
    {
        let said: Vec<String> = stages
            .iter()
            .filter_map(Value::as_str)
            .map(|stage| format!("no human decision is recorded for {stage}"))
            .collect();
        lines.push(format!("Note: {}", said.join("; ")));
    }
    if let Some(unknown) = applied["direct_writes"]["unknown"].as_str() {
        lines.push(format!("Direct writes: unknown, {}", one_line(unknown)));
    }
    let next = one_line(&session.next_action);
    lines.push(format!(
        "Next action: {}",
        if next.is_empty() {
            "none is set"
        } else {
            &next
        }
    ));
    lines.push(
        "Run `chough next` for the next valid action, or add --json for the full report.".into(),
    );
    lines.join("\n")
}

fn ensure_active(session: &Checkpoint) -> Result<()> {
    ensure!(
        session.stage.status == "active",
        "the stage is paused; run `chough stage resume` first"
    );
    Ok(())
}

fn ensure_main(session: &Checkpoint, verb: &str) -> Result<()> {
    ensure!(
        !is_side(&session.stage.current),
        "cannot {verb} from side stage {}; run `chough stage return` first",
        session.stage.current
    );
    Ok(())
}

/// How to record a human's decision on a gate on their behalf (REQ-cli-050).
/// `Continue <stage>` with the checkpoint's own next action, or alone when that action is
/// just `Continue <stage>`, as a stage move leaves it in place of a gate close's (t38n F1).
fn continue_action(stage: &str, next_action: &str) -> String {
    let plain = format!("Continue {stage}");
    if next_action.trim().is_empty() || next_action.trim() == plain {
        format!("{plain}.")
    } else {
        format!("{plain}: {next_action}")
    }
}

/// CLI-1 (REQ-cli-076): at intent, design and build, a change-carrying
/// session with no open gate names the command that moves the lifecycle forward and the
/// human decision that belongs to a person, so a newcomer never strands at
/// `Continue <stage>` with no Run: line. Intent names the advance once its criteria are
/// referenced; a session carrying no native change keeps the generic action.
fn change_stage_action(session: &Checkpoint, native: bool) -> Option<Action> {
    // #388: a session no native change can apply to (no SpecSync configuration, or a
    // recorded `no_native_change`) gets the same stage guidance, without the native steps.
    let without = session.native_change.is_none();
    if without && native {
        return None;
    }
    let current = session.stage.current.as_str();
    let next = if session.next_action.trim() == format!("Continue {current}") {
        String::new()
    } else {
        sentence(&session.next_action)
    };
    let (tail, reason, command) = match current {
        "intent" if !session.references.criteria.is_empty() => (
            "When intent is ready, ask the human to approve it (`chough checkpoint --awaiting-human \"Approve intent\" --holds intent`), then advance to `plan` (`chough stage advance --to plan`) or `design` if visuals or interactions change (`chough stage advance`).",
            "Human intent must be confirmed before planning; drive every stage in order so the trail stays in sync.",
            "chough stage advance --to plan",
        ),
        "design" => (
            "When the prototype and companion are ready, ask the human to approve them (`chough checkpoint --awaiting-human \"Approve design\" --holds design`), then advance to `plan` (`chough stage advance`).",
            "Design changes need human approval of the prototype and companion together before entering plan.",
            "chough stage advance",
        ),
        "plan" if without => (
            "When the plan is ready, ask the human to approve it (`chough checkpoint --awaiting-human \"Approve the plan\" --holds plan`), then advance to `build` (`chough stage advance`).",
            "The human approves the plan before build; drive every stage in order so the trail stays in sync.",
            "chough stage advance",
        ),
        "build" if without => (
            "Implement within the approved plan, then advance to `test` (`chough stage advance`) and record test evidence there.",
            "Build ends at `test`; drive every stage in order.",
            "chough stage advance",
        ),
        "build" => (
            "Implement within approved scope, record self-driven steps under your own actor, and advance to `test` (`chough stage advance`) before checking or shipping.",
            "Build ends at `test`, not at `check` or `ship`; drive every stage in order.",
            "chough stage advance",
        ),
        "accept" if without => (
            "Ask the human to review the work (`chough checkpoint --awaiting-human \"Review the work\" --holds accept`), record their decision with `chough checkpoint --close-gate`, then advance to `done` (`chough stage advance`).",
            "Accept is the human's review of the work; it closes the session at done.",
            "chough stage advance",
        ),
        _ => return None,
    };
    Some(Action {
        action: format!("Continue {current}: {next}{tail}"),
        reason: reason.into(),
        command: Some(command.into()),
    })
}

/// The human's decision to ship at accept, as `chough change ship` records it: the review
/// as them, then the native ship, and the gate closed only after it (REQ-cli-059), so
/// nothing under `.chough/` changes between `change check --commit` and finalize.
fn ship_command(id: &str) -> String {
    format!(
        "`chough change ship {id} --close-gate \"<gate>\"` and the relay, which reviews as them, ships, then closes the gate"
    )
}

/// Whether SpecSync's next action names its definition approval, which is the human's
/// decision at the scope gate (REQ-cli-021).
pub(super) fn names_native_approval(next: &str) -> bool {
    next.contains("specsync change approve")
}

/// Whether SpecSync's next action names its review, which is the human's decision at
/// the review gate (REQ-cli-021, t38m F1).
pub(super) fn names_native_review(next: &str) -> bool {
    next.contains("specsync change review")
}

/// SpecSync's next action as Chough shows it (REQ-cli-021, t38j, t38m F1): an approval
/// it names for an actor is shown as the human's scope gate, and a review it names for
/// a reviewer as the human's review gate, never as a command for the agent.
pub(super) fn shown_native_next(next: &str) -> String {
    if names_native_approval(next) {
        "the human's scope approval: open the scope gate with `chough checkpoint --awaiting-human \"<gate>\" --drives approve` and record their decision with `chough checkpoint --close-gate`; never approve it yourself".into()
    } else if names_native_review(next) {
        "the human's review: open the review gate with `chough checkpoint --awaiting-human \"<gate>\" --holds accept --drives review` and record their decision to ship with `chough change ship <id> --close-gate \"<gate>\"`, or not to ship with `chough checkpoint --close-gate \"<gate>\"` and `--verdict block`; never review it yourself".into()
    } else {
        next.to_string()
    }
}

pub(super) const CLOSE_GATE_COMMAND: &str = "chough checkpoint --close-gate \"<gate>\" --decided-by \"<who>\" --words \"<their words>\" --where \"<where>\" --recorded-by \"<agent>\"";

/// The fork seam question, verbatim from the workflow skill's Fork section
/// (`.agents/skills/chough-workflow/references/plan.md`, "## Fork"). REQ-cli-078
/// (DISC-1) prints it as advisory output; it is never a gate.
const FORK_SEAM_QUESTION: &str =
    "can this slice be cut into a left half and a right half with no shared file?";

/// The exact worker-report command shape from the workflow skill's Fork section
/// (`.agents/skills/chough-workflow/references/plan.md`, "## Fork"). REQ-cli-078
/// (DISC-1) prints it on the plan -> build success path as advisory output; it is
/// never a gate.
const WORKER_REPORT_COMMAND: &str = "chough --root <manager-clone> inbox add --session <manager-key> --from <name> --kind completed --text \"<what finished>\"";

/// What keeps an open session at done open (REQ-history-006), as the action that
/// closes it (REQ-cli-021): an authorized release it has not yet entered, then
/// unfolded inbox entries. None when nothing does.
fn kept_open_action(root: &Path, session: &Checkpoint) -> Option<Action> {
    let id = crate::sessions::checkpoint_path(root)
        .ok()
        .and_then(|relative| crate::sessions::id_of(&relative))?;
    // The session archives itself at the move from release into done, so a release is
    // still ahead only while the last move into done did not come from release.
    let released = session
        .source
        .as_ref()
        .map(crate::session_md::timeline)
        .and_then(Result::ok)
        .and_then(|entries| {
            entries.into_iter().rev().find(|entry| {
                entry.transition.to == "done"
                    && STAGE_KINDS.contains(&entry.transition.kind.as_str())
            })
        })
        .is_some_and(|entry| entry.transition.from == "release");
    if !released
        && crate::prefs::authorized(root, session, "release")
            .ok()
            .flatten()
            .is_some()
    {
        return Some(Action {
            action: "Release is authorized for this cycle: enter it. The session stays open for the release and archives itself at the move from release into done.".into(),
            // REQ-history-006.
            reason: "The move into done kept this session open because release is authorized.".into(),
            command: Some("chough stage enter release --reason \"<request>\"".into()),
        });
    }
    let count = crate::sessions::unfolded(root, &id)
        .ok()
        .filter(|count| *count > 0)?;
    Some(Action {
        action: format!(
            "This session stays open: {count} unfolded inbox {}. Fold them with `chough inbox fold`, then run `chough doctor --fix` to archive the session, and start the next piece of work in a new session after that.",
            if count == 1 { "entry" } else { "entries" }
        ),
        // REQ-history-006.
        reason: "The move into done keeps a session open while its inbox holds unfolded entries."
            .into(),
        command: Some("chough inbox fold".into()),
    })
}

/// Whether the session is fresh from `chough init` or `session new`: no stage move on
/// its Timeline yet (#76).
fn fresh(session: &Checkpoint) -> bool {
    let moved = |kind: &str| STAGE_KINDS.contains(&kind);
    let saved = session
        .source
        .as_ref()
        .map(crate::session_md::timeline)
        .and_then(Result::ok)
        .is_some_and(|entries| entries.iter().any(|entry| moved(&entry.transition.kind)));
    !saved && !session.pending.iter().any(|entry| moved(&entry.kind))
}

/// How the scope of `change` is approved again (REQ-cli-022): the human's decision at
/// a scope gate that drives the approval (REQ-cli-030, REQ-records-008), or, on
/// authority they gave in advance, the acting agent's approval quoting it
/// (REQ-cli-029); never a command for the human to run.
fn reapproval(change: &str) -> String {
    format!(
        "open the scope gate with `chough checkpoint --awaiting-human \"Approve the changed scope of {change}\" --drives approve`, and when the human decides, record it with `{CLOSE_GATE_COMMAND}`, which runs the approval as them; on authority they gave in advance, record specsync change approve {change} --actor \"<agent>-<terminal>\" --note \"Approved under <the human's words> (<source>); covered scope: <scope>; limits: <limits>. Recorded by <agent> (<model>, hc <terminal>).\" instead. Then run chough change check {change}."
    )
}

/// An open human gate holds advance and skip out of the stage it holds (REQ-cli-030);
/// no reason bypasses it. A gate holding a later stage does not stop a move out of an
/// earlier one (#237). `leaving` is every stage the move leaves.
fn ensure_no_open_human_gate(session: &Checkpoint, kind: &str, leaving: &[&str]) -> Result<()> {
    let gates: Vec<&String> = session
        .awaiting_human
        .iter()
        .filter(|gate| leaving.contains(&crate::session_md::gate(session, gate).holds.as_str()))
        .collect();
    if gates.is_empty() {
        return Ok(());
    }
    let more = match gates.len().saturating_sub(3) {
        0 => String::new(),
        rest => format!(" (and {rest} more)"),
    };
    bail!(
        "{kind} refused (refused:awaiting-human): waiting for a human decision: {}{more}; record the human's decision on a gate with `{CLOSE_GATE_COMMAND}`, move a gate that belongs to a later stage with `chough checkpoint --move-gate \"<gate>\" --holds <stage>` (it stays open), or withdraw gates no human decision closes with `chough checkpoint --clear-awaiting-human` (re-pass gates still waiting with --awaiting-human)",
        gates
            .iter()
            .take(3)
            .map(|gate| gate.as_str())
            .collect::<Vec<_>>()
            .join("; ")
    )
}

/// Leaving test needs every case referenced in the checkpoint to have a latest
/// observation, by recorded time and then ID, that did not fail, or one that a local
/// bug of any status links (issue #39). Describes the first such failure by case ID.
fn unlinked_failure(root: &Path, session: &Checkpoint) -> Result<Option<String>> {
    if session.references.cases.is_empty() {
        return Ok(None);
    }
    unlinked_failure_in(root, session, &evidence::load_all(root)?)
}

/// [`unlinked_failure`] on entries already read.
fn unlinked_failure_in(
    root: &Path,
    session: &Checkpoint,
    observations: &[evidence::Evidence],
) -> Result<Option<String>> {
    if session.references.cases.is_empty() {
        return Ok(None);
    }
    let linked: BTreeSet<String> = bugs::observation_references(root)?
        .into_iter()
        .flat_map(|(_, ids)| ids)
        .collect();
    let failures: Vec<(&String, &String)> = latest_runs(session, observations)
        .into_iter()
        .filter_map(|(case, latest)| {
            latest
                .filter(|latest| {
                    latest.outcome == evidence::Outcome::Failed && !linked.contains(&latest.id)
                })
                .map(|latest| (case, &latest.id))
        })
        .collect();
    let Some((case, observation)) = failures.first() else {
        return Ok(None);
    };
    let others = match failures.len() - 1 {
        0 => String::new(),
        1 => " (and 1 more such case)".into(),
        more => format!(" (and {more} more such cases)"),
    };
    Ok(Some(format!(
        "case {case} latest observation {observation} failed and no bug links it{others}; rerun the case until it passes, or link the failure with `chough bug add ... --observation {observation}` or `chough bug update <bug> --observation {observation}`"
    )))
}

/// Each case the checkpoint references, once, with its latest executed observation by
/// recorded time, then ID, or None when it has none; a not-run attempt executed nothing.
/// Only an entry the checkpoint references, by its ID or an alias, counts: one a refused
/// write left in the folder is no run of the session's (REQ-cli-032).
fn latest_runs<'a>(
    session: &'a Checkpoint,
    observations: &'a [evidence::Evidence],
) -> Vec<(&'a String, Option<&'a evidence::Evidence>)> {
    let referenced: BTreeSet<&String> = session.references.cases.iter().collect();
    let held: BTreeSet<&String> = session.observations.iter().collect();
    referenced
        .into_iter()
        .map(|case| {
            let latest = observations
                .iter()
                .filter(|record| {
                    held.contains(&record.id)
                        || record.aliases.iter().any(|alias| held.contains(alias))
                })
                .filter(|record| record.cases.iter().any(|link| &link.id == case))
                .filter(|record| record.outcome != evidence::Outcome::NotRun)
                .max_by(|a, b| {
                    (a.observed_at_unix_seconds, &a.id).cmp(&(b.observed_at_unix_seconds, &b.id))
                });
            (case, latest)
        })
        .collect()
}

/// The `chough cases run` command for each case the checkpoint references whose latest
/// executed run is not current, in the environment that run recorded (REQ-cli-021, F4),
/// as after the accept step's first check materializes the requirement text. None when
/// the entries cannot be read; a run whose freshness cannot be read is not rerun.
fn rerun_commands(
    root: &Path,
    session: &Checkpoint,
    observations: Option<&[evidence::Evidence]>,
) -> Vec<String> {
    let Some(all) = observations else {
        return vec![];
    };
    let reads = evidence::Reads::new(root);
    let current = evidence::snapshot(root);
    // A case that is retired or no longer defined cannot be run again (`chough cases run`
    // refuses it), so it is never named for a rerun; the suite is read once.
    let digests = crate::cases::Digests::new(root);
    latest_runs(session, all)
        .into_iter()
        .filter_map(|(case, latest)| {
            let run = latest?;
            if matches!(digests.current(case), Ok(None)) {
                return None;
            }
            (!reads.is_current(run, &current).unwrap_or(true))
                .then(|| format!("chough cases run {case} --environment {}", run.environment))
        })
        .collect()
}

/// Each command in backticks, joined with commas and a final `and`.
fn quoted_list(commands: &[String]) -> String {
    let quoted: Vec<String> = commands
        .iter()
        .map(|command| format!("`{command}`"))
        .collect();
    match quoted.as_slice() {
        [] => String::new(),
        [one] => one.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

/// REQ-cli-077: what the session's verification evidence covers of the requirements
/// its native change's deltas add or modify, at the test->accept boundary. `next`
/// advertises this gate at test and the advance enforces it; one check reads both.
pub(super) enum TestCoverage {
    /// The change links no requirements: the gate has nothing to name, and the
    /// advance is not held for evidence.
    NoRequirements,
    /// A passed verification names a commit for the change, or the session's
    /// recorded evidence rows name every linked requirement.
    Covered,
    /// The linked requirements no evidence covers, in order.
    Uncovered(Vec<String>),
}

/// The requirement IDs `change`'s deltas add or modify, across every module: what the
/// change's criteria and cases bind (REQ-cli-077). Only deltas the effective
/// definition approval digests: an added or edited delta file is the native gate's to
/// refuse, and the advance reads this after that gate, so `next` names what the
/// approval actually carries. A missing or unreadable deltas folder, or a ledger that
/// cannot be read, links none; the native gates refuse those by name before the
/// advance's evidence gate runs.
pub(super) fn linked_requirements(root: &Path, change: &str) -> BTreeSet<String> {
    let Ok(Some(digests)) = approved_digests(root, change, None) else {
        return BTreeSet::new();
    };
    let relative = format!(".specsync/changes/{change}/deltas");
    let Ok(entries) = local_path(root, &relative).and_then(|dir| Ok(std::fs::read_dir(dir)?))
    else {
        return BTreeSet::new();
    };
    let mut found = BTreeSet::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(module) = name.strip_suffix(".md") else {
            continue;
        };
        let Ok(Some(bytes)) = native_file(root, &format!("{relative}/{name}")) else {
            continue;
        };
        if digests
            .get(module)
            .map(|d| *d == delta_digest(module, &bytes))
            != Some(true)
        {
            continue;
        }
        if let Ok(text) = String::from_utf8(bytes) {
            found.extend(added_or_modified(&text));
        }
    }
    found
}

/// The coverage `change`'s linked requirements have in the session's verification
/// records (REQ-cli-077): a passed `verification.json` naming a commit for the change
/// covers every linked requirement; otherwise the session's own recorded evidence
/// rows, each naming the requirements it shows, cover what they name. Any recorded
/// row counts: a failed run is the bug mechanism's to judge, not this gate's.
pub(super) fn test_coverage(root: &Path, session: &Checkpoint, change: &str) -> TestCoverage {
    let linked = linked_requirements(root, change);
    if linked.is_empty() {
        return TestCoverage::NoRequirements;
    }
    let verified = native_file(
        root,
        &format!(".specsync/changes/{change}/verification.json"),
    )
    .ok()
    .flatten()
    .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
    .is_some_and(|value| {
        value.get("passed").and_then(Value::as_bool) == Some(true)
            && value
                .get("commit")
                .and_then(Value::as_str)
                .is_some_and(|commit| !commit.trim().is_empty())
    });
    if verified {
        return TestCoverage::Covered;
    }
    let entries = evidence::load_session(root, &session.meta.id).unwrap_or_default();
    let covered: BTreeSet<&str> = entries
        .iter()
        .flat_map(|entry| entry.requirements.iter().map(String::as_str))
        .collect();
    let uncovered: Vec<String> = linked
        .into_iter()
        .filter(|id| !covered.contains(id.as_str()))
        .collect();
    if uncovered.is_empty() {
        TestCoverage::Covered
    } else {
        TestCoverage::Uncovered(uncovered)
    }
}

/// Whether every case the checkpoint references passed on its latest executed run (F7);
/// false when it references none.
fn every_case_passed(session: &Checkpoint, observations: &[evidence::Evidence]) -> bool {
    if session.references.cases.is_empty() {
        return session.native_change.is_none() && latest_held_passed(session, observations);
    }
    latest_runs(session, observations)
        .iter()
        .all(|(_, latest)| latest.is_some_and(|run| run.outcome == evidence::Outcome::Passed))
}

/// With no case referenced and no native change, a passing `chough evidence add` is the
/// test evidence: the checkpoint's latest run observation, by recorded time, passed
/// (REQ-cli-038, #388).
fn latest_held_passed(session: &Checkpoint, observations: &[evidence::Evidence]) -> bool {
    let held: BTreeSet<&String> = session.observations.iter().collect();
    observations
        .iter()
        .filter(|record| {
            held.contains(&record.id) || record.aliases.iter().any(|alias| held.contains(alias))
        })
        .filter(|record| record.outcome != evidence::Outcome::NotRun)
        .max_by(|a, b| {
            (a.observed_at_unix_seconds, &a.id).cmp(&(b.observed_at_unix_seconds, &b.id))
        })
        .is_some_and(|record| record.outcome == evidence::Outcome::Passed)
}

/// The checkpoint's next action as a sentence of its own, ended and followed by a space,
/// so the guidance after it never runs on (F7); empty when there is none.
fn sentence(text: &str) -> String {
    let text = text.trim();
    if text.is_empty() {
        String::new()
    } else if text.ends_with(['.', '!', '?']) {
        format!("{text} ")
    } else {
        format!("{text}. ")
    }
}

/// Apply a move to the next stage, checking the gates that apply to it.
/// What a backfill's output says about its quote.
const BACKFILL_EVIDENCE: &str = "The quote and commit are evidence only; no human approval or review is recorded, and native state decided the gate now.";

/// Parse `--at`: Unix seconds or `YYYY-MM-DDTHH:MM:SSZ`.
fn parse_at(text: &str) -> Result<u64> {
    let text = text.trim();
    if !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()) {
        return text
            .parse()
            .map_err(|_| anyhow::anyhow!("--at {text:?} is out of range"));
    }
    let bad = || {
        anyhow::anyhow!(
            "--at {} is not Unix seconds or YYYY-MM-DDTHH:MM:SSZ",
            crate::leaks::shown("--at", text)
        )
    };
    let bytes = text.as_bytes();
    if bytes.len() != 20
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b'T'
        || bytes[13] != b':'
        || bytes[16] != b':'
        || bytes[19] != b'Z'
    {
        return Err(bad());
    }
    let number = |range: std::ops::Range<usize>| -> Result<i64> {
        let part = &text[range];
        ensure!(part.bytes().all(|byte| byte.is_ascii_digit()), bad());
        Ok(part.parse()?)
    };
    let (year, month, day) = (number(0..4)?, number(5..7)?, number(8..10)?);
    let (hour, minute, second) = (number(11..13)?, number(14..16)?, number(17..19)?);
    ensure!(
        (1970..=9999).contains(&year)
            && (1..=12).contains(&month)
            && (1..=31).contains(&day)
            && hour < 24
            && minute < 60
            && second < 60,
        bad()
    );
    // Howard Hinnant's days_from_civil.
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    let seconds = days * 86_400 + hour * 3_600 + minute * 60 + second;
    ensure!(
        crate::timing::utc(seconds as u64) == text,
        "--at {text:?} is not a calendar date"
    );
    Ok(seconds as u64)
}

/// Git under the stop watch (FLOW-14): a stop stops it and ends Chough by the signal.
fn git_output(root: &Path, args: &[&str]) -> Option<std::process::Output> {
    crate::records::run_owned(
        std::process::Command::new("git")
            .args(args)
            .current_dir(root),
        None,
    )
    .ok()
}

/// Check a backfill's time and evidence before any native read or record.
fn backfill_evidence(root: &Path, at: &str, commit: &str, quote: &str) -> Result<(u64, Backfill)> {
    ensure_text("quote", quote)?;
    let at = parse_at(at)?;
    let recorded = now()?;
    ensure!(
        at <= recorded,
        "backfill refused: --at {} is in the future",
        crate::timing::utc(at)
    );
    let (latest, _) = recent_transitions(root, 1).map_err(|error| {
        anyhow::anyhow!("backfill refused: the latest transition is unreadable: {error:#}")
    })?;
    if let Some(record) = latest.last() {
        let Some(previous) = record.get("at_unix_seconds").and_then(Value::as_u64) else {
            bail!("backfill refused: the latest transition has no readable time");
        };
        ensure!(
            at >= previous,
            "backfill refused: --at {} is before the latest recorded transition at {}; history stays in time order",
            crate::timing::utc(at),
            crate::timing::utc(previous)
        );
    }
    ensure!(
        !commit.trim().is_empty() && !commit.starts_with('-'),
        "backfill refused: --commit {commit:?} does not resolve to a commit"
    );
    let resolved = git_output(
        root,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            &format!("{commit}^{{commit}}"),
        ],
    )
    .filter(|output| output.status.success())
    .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
    .filter(|sha| !sha.is_empty())
    .ok_or_else(|| {
        anyhow::anyhow!("backfill refused: --commit {commit:?} does not resolve to a commit")
    })?;
    let ancestor = git_output(root, &["merge-base", "--is-ancestor", &resolved, "HEAD"])
        .is_some_and(|output| output.status.success());
    ensure!(
        ancestor,
        "backfill refused: commit {resolved} is not an ancestor of HEAD"
    );
    Ok((
        at,
        Backfill {
            recorded_at_unix_seconds: recorded,
            commit: resolved,
            quote: quote.to_string(),
        },
    ))
}

/// Check one forward step from `route.0` to `route.1` as `stage advance` checks it: on
/// leaving test, open blocking bugs and an unlinked failure, then the destination's
/// native gate. `read` holds the native state once read, so a batch of steps shares one
/// read (REQ-cli-052). Returns the gate label to record, if the destination has a gate.
fn forward_step(
    root: &Path,
    session: &Checkpoint,
    kind: &str,
    route: (&str, &str),
    read: &mut Option<NativeState>,
) -> Result<Option<String>> {
    let (from, to) = route;
    if from == "test" && to == "accept" {
        let blocking = bugs::open_blocking(root, session)?;
        if !blocking.stops.is_empty() {
            let pending = bugs::fix_pending_among(root, &blocking.stops).unwrap_or_default();
            let needs_fix: Vec<&String> = blocking
                .stops
                .iter()
                .filter(|id| !pending.iter().any(|pending| pending == *id))
                .collect();
            if needs_fix.is_empty() {
                bail!(
                    "{kind} refused (refused:blocking-bugs): acceptance-blocking bugs {} are fix-pending-verification. Rerun the affected cases, then mark each verified with `chough bug update <id> --status verified` once a later run passes. Do not go back to build.",
                    pending.join(", ")
                );
            }
            bail!(
                "{kind} refused (refused:blocking-bugs): open acceptance-blocking bugs {}; go back to build, fix and retest",
                needs_fix
                    .iter()
                    .map(|id| id.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        if let Some(refusal) = unlinked_failure(root, session)? {
            bail!("{kind} refused (refused:unlinked-failure): {refusal}");
        }
    }
    if prerequisite(to).is_none() {
        return Ok(None);
    }
    let state = match read {
        Some(state) => state.clone(),
        None => read
            .insert(native_state(root, session.native_change.as_deref())?)
            .clone(),
    };
    let Some(gate) = gate_for_state(root, session, to, state) else {
        return Ok(None);
    };
    ensure!(
        gate.allowed,
        "{} refused ({}): {}",
        kind,
        gate.label,
        gate.detail
    );
    if from == "test" && to == "accept" {
        // REQ-cli-077: the evidence gate `next` advertises at test is the gate the
        // advance enforces here; both read `test_coverage`. The native gate above has
        // already refused a change whose deltas cannot be trusted.
        if let Some(change) = session.native_change.as_deref()
            && let TestCoverage::Uncovered(uncovered) = test_coverage(root, session, change)
        {
            bail!(
                "{kind} refused (refused:no-test-evidence): no verification evidence covers {}: run the affected cases with `chough cases run <case-id> --environment <env>`, or record a manual result with `chough evidence add --requirement <id>`; native verification is not product proof.",
                uncovered.join(", ")
            );
        }
    }
    if from == "plan" && to == "build" {
        // REQ-cli-078 (DISC-1), #532: the advisory worker-report shape, on the
        // success path only; a refused move prints nothing here.
        teach_worker_report(session);
    }
    Ok(Some(gate.label))
}

/// REQ-cli-078 (DISC-1), #532: the one advisory stderr line after the first
/// successful plan -> build advance of a session, naming the exact worker-report
/// command shape from the workflow skill's Fork section, so a manager agent can
/// dispatch without reading the skill. Once per session: a later re-advance into
/// build — after the session went back to plan — prints nothing, because the manager
/// already has the shape and the line competes with the move's own report. Known
/// limitation: the once-per-session check counts only `advance` and `skip` entries
/// into build, so a session that entered build through resume, return or reset, went
/// back to plan, and advances again sees the advisory once more. Advisory only: no
/// gate reads or refuses on it, and stdout is never touched (the CLI-2 pattern of
/// change.rs's teach_next).
fn teach_worker_report(session: &Checkpoint) {
    let entered_build_before = timeline_entries(session).iter().any(|entry| {
        (entry.transition.kind == "advance" || entry.transition.kind == "skip")
            && entry.transition.to == "build"
    });
    if entered_build_before {
        return;
    }
    let mut err = crate::records::Quiet(std::io::stderr().lock());
    let _ = writeln!(
        err,
        "Next: advisory, no gate reads it: if this plan forks, each worker reports into the manager's checkout with `{WORKER_REPORT_COMMAND}`; the Fork section of .agents/skills/chough-workflow/references/plan.md is the source of truth."
    );
}

/// `stage advance --to <target>`: every main stage up to `target` on one native read.
/// Every step is checked before the first transition is recorded, so a refused step
/// records nothing (REQ-cli-052). Returns the applied move and the native read it made.
fn advance_to(
    root: &Path,
    session: &mut Checkpoint,
    target: &str,
    note: Option<&str>,
    reasoned: bool,
) -> Result<(Value, Option<NativeState>)> {
    ensure_active(session)?;
    ensure_main(session, "advance")?;
    let from = session.stage.current.clone();
    let start = position(&from).ok_or_else(|| {
        anyhow::anyhow!(
            "{from} is not on the advance path; `stage advance --to` moves through main stages only, so use `chough stage advance`"
        )
    })?;
    let end = position(target).ok_or_else(|| {
        anyhow::anyhow!(
            "{} is not a main stage on the advance path; `--to` takes design, plan, build, test, accept or done",
            crate::leaks::shown("--to", target)
        )
    })?;
    ensure!(
        end > start,
        "{target} is not ahead of {from}; `stage advance --to` only moves forward (use `chough stage back --to <stage> --reason \"<why>\"` or `chough stage reset --reason \"<why>\"` to go back)"
    );
    // Every stage the move leaves counts (REQ-cli-030).
    ensure_no_open_human_gate(session, "advance", &ORDER[start..end])?;
    let mut read = None;
    let mut steps = Vec::new();
    for index in start..end {
        let route = (ORDER[index], ORDER[index + 1]);
        let kind = format!("advance {} -> {}", route.0, route.1);
        let label = forward_step(root, session, &kind, route, &mut read)
            .map_err(|error| anyhow::anyhow!("{error:#}; nothing was recorded"))?;
        steps.push((route, label));
    }
    // REQ-cli-031 (#390, Leif's decision B): a plan or accept that no native lifecycle
    // gates and that holds no human decision is passed only with a reason.
    let unattended: Vec<&str> = steps
        .iter()
        .filter(|((step_from, _), label)| unattended_step(session, step_from, label.as_deref()))
        .map(|((step_from, _), _)| *step_from)
        .collect();
    ensure!(
        unattended.is_empty() || reasoned,
        "refused:no-human-decision: no human decision is recorded for {}, and no native lifecycle gates it, so nothing was recorded. Give the reason this move goes on without one: `chough stage advance --to {target} --reason \"<why>\"`; it lands in the Timeline",
        unattended.join(" or ")
    );
    let unattended: Vec<String> = unattended.into_iter().map(String::from).collect();
    let mut applied_steps = Vec::new();
    for ((step_from, step_to), label) in &steps {
        if let Err(error) = log_transition(
            root,
            session,
            "advance",
            (step_from, step_to),
            note,
            label.as_deref(),
            vec![],
        ) {
            // Entries are written only with the save, so nothing of the batch is left.
            bail!(
                "advance {step_from} -> {step_to} could not be recorded: {error:#}; nothing was saved"
            );
        }
        applied_steps.push(json!({"from": step_from, "to": step_to, "gate": label}));
    }
    session.stage.current = target.to_string();
    session.stage.iteration = 1;
    let gate = steps.last().and_then(|(_, label)| label.clone());
    let mut applied = json!({"kind": "advance", "from": from, "to": target, "gate": gate, "steps": applied_steps});
    if !unattended.is_empty() {
        applied["unattended"] = json!(unattended);
    }
    Ok((applied, read))
}

/// Whether leaving `stage` under `label` passes a plan or accept that no native
/// lifecycle gates and that holds no human decision (REQ-cli-031, #390).
fn unattended_step(session: &Checkpoint, stage: &str, label: Option<&str>) -> bool {
    matches!(stage, "plan" | "accept")
        && matches!(
            label,
            Some("ungated:not-configured" | "ungated:sdd-disabled")
        )
        && !human_decided_at(session, stage)
}

/// The plan or accept that an earlier advance left ungated, with no human decision.
fn passed_unattended(session: &Checkpoint) -> Vec<String> {
    let entries = timeline_entries(session);
    ["plan", "accept"]
        .into_iter()
        .filter(|stage| {
            entries.iter().any(|entry| {
                entry.transition.kind == "advance"
                    && entry.transition.from == *stage
                    && entry.transition.to != *stage
                    && matches!(
                        entry.transition.gate.as_deref(),
                        Some("ungated:not-configured" | "ungated:sdd-disabled")
                    )
            }) && !human_decided_at(session, stage)
        })
        .map(String::from)
        .collect()
}

/// The session's Timeline as it was read, or none when it cannot be.
fn timeline_entries(session: &Checkpoint) -> Vec<crate::session_md::Entry> {
    session
        .source
        .as_ref()
        .map(crate::session_md::timeline)
        .and_then(Result::ok)
        .unwrap_or_default()
}

/// Whether a human's decision closed a gate held at `stage`: a gate-closed entry at that
/// stage whose gate a recorded decision names.
fn human_decided_at(session: &Checkpoint, stage: &str) -> bool {
    let entries = timeline_entries(session);
    entries.iter().any(|entry| {
        let transition = &entry.transition;
        transition.kind == GATE_CLOSED
            && transition.from == stage
            && transition
                .reason
                .as_deref()
                .or(transition.gate.as_deref())
                .is_some_and(|gate| {
                    session
                        .decisions
                        .iter()
                        .any(|decision| decision.contains(&format!(" decided \"{gate}\":")))
                })
    })
}

fn move_forward(
    root: &Path,
    session: &mut Checkpoint,
    kind: &str,
    reason: Option<&str>,
    backfill: Option<(u64, Backfill)>,
) -> Result<(Value, Option<NativeState>)> {
    ensure_active(session)?;
    ensure_main(session, kind)?;
    let from = session.stage.current.clone();
    ensure_no_open_human_gate(session, kind, &[from.as_str()])?;
    ensure!(
        backfill.is_none() || from != "release",
        "backfill refused: release to done cannot be backfilled; advance it when it happens"
    );
    let to = if from == "release" {
        "done".to_string()
    } else {
        let index = position(&from).ok_or_else(|| {
            anyhow::anyhow!("unknown stage {}", crate::leaks::shown("stage", &from))
        })?;
        match ORDER.get(index + 1) {
            Some(next) => (*next).to_string(),
            None => bail!(
                "done is terminal; release is entered only with `chough stage enter release` when authorized"
            ),
        }
    };
    let mut read = None;
    let gate_label = forward_step(root, session, kind, (&from, &to), &mut read)?;
    let evidence = backfill.as_ref().map(|(at, backfill)| {
        json!({
            "at_unix_seconds": at,
            "recorded_at_unix_seconds": backfill.recorded_at_unix_seconds,
            "commit": backfill.commit,
            "quote": backfill.quote,
            "evidence": BACKFILL_EVIDENCE,
        })
    });
    log_transition_at(
        root,
        session,
        kind,
        (&from, &to),
        reason,
        gate_label.as_deref(),
        vec![],
        backfill,
        None,
    )?;
    session.stage.current = to.clone();
    session.stage.iteration = 1;
    let mut applied = json!({"kind": kind, "from": from, "to": to, "gate": gate_label});
    if let Some(evidence) = evidence {
        applied["backfill"] = evidence;
    }
    Ok((applied, read))
}

fn move_back(
    root: &Path,
    session: &mut Checkpoint,
    kind: &str,
    target: &str,
    reason: &str,
) -> Result<Value> {
    ensure_text("reason", reason)?;
    ensure!(
        is_main(target),
        "{} is not a main stage",
        crate::leaks::shown("--to", target)
    );
    let from = session.stage.current.clone();
    let origin = session
        .stage
        .callers
        .first()
        .map_or(from.as_str(), |caller| caller.stage.as_str())
        .to_string();
    let origin_index = position(&origin).unwrap_or(ORDER.len() - 1);
    let target_index = position(target).unwrap_or(0);
    if kind == "back" {
        ensure_active(session)?;
        ensure_main(session, "go back")?;
        ensure!(
            target_index < origin_index,
            "back goes to an earlier stage than {from}"
        );
    }
    let mut gate_label = None;
    if let Some(gate) = destination_gate(root, session, target)? {
        ensure!(
            gate.allowed,
            "{kind} refused ({}): {}",
            gate.label,
            gate.detail
        );
        gate_label = Some(gate.label);
    }
    let mut refresh: Vec<String> = ORDER[target_index..=origin_index.max(target_index)]
        .iter()
        .filter(|stage| **stage != "done")
        .map(|stage| refresh_note(stage).to_string())
        .collect();
    if !session.references.cases.is_empty() || !session.observations.is_empty() {
        refresh.push(format!(
            "checkpoint references: {} case(s) and {} observation(s) to re-check with `chough status`",
            session.references.cases.len(),
            session.observations.len()
        ));
    }
    if target_index <= 2
        && let NativeState::State(state, _) = native_state(root, session.native_change.as_deref())?
        && state != "draft"
    {
        refresh.push(format!(
            "native: the definition is {state}; changing intent, contract, acceptance criteria or scope needs native reapproval. Follow `{}`; Chough does not change native state.",
            status_command(session.native_change.as_deref())
        ));
    }
    log_transition(
        root,
        session,
        kind,
        (&from, target),
        Some(reason),
        gate_label.as_deref(),
        refresh.clone(),
    )?;
    if kind == "reset" {
        // A reset starts a new cycle, so the old next action no longer applies. The
        // reason is kept on one line and cut so the next action stays within 4096 bytes;
        // the transition keeps it whole.
        let head = format!("New cycle from {from} after reset: ");
        let tail = ". Create or record the native change (chough change new, then chough checkpoint --native-change <id>) and set the next action.";
        let room = 4_096 - head.len() - tail.len();
        let mut line = String::new();
        for character in reason
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .chars()
        {
            if line.len() + character.len_utf8() > room {
                break;
            }
            line.push(character);
        }
        session.next_action = format!("{head}{line}{tail}");
    }
    session.stage.current = target.into();
    session.stage.callers.clear();
    session.stage.status = "active".into();
    session.stage.iteration = 1;
    Ok(json!({"kind": kind, "from": from, "to": target, "refresh": refresh}))
}

pub(super) fn run(root: &Path, command: StageCommand, as_json: bool) -> Result<()> {
    let mut session = read_checkpoint(root)?;
    let mut applied = match command {
        StageCommand::Show => None,
        StageCommand::Advance { note, to, reason } => {
            if let Some(note) = &note {
                ensure_text("note", note)?;
            }
            if let Some(reason) = &reason {
                ensure_text("reason", reason)?;
            }
            // The Timeline entry records the note and the reason, each when given, so
            // neither is dropped when both are.
            let both = match (&note, &reason) {
                (Some(note), Some(reason)) => Some(format!("{note}; reason: {reason}")),
                _ => None,
            };
            let recorded = both.as_deref().or(reason.as_deref()).or(note.as_deref());
            let earlier = passed_unattended(&session);
            let (mut applied, _) = match to {
                Some(target) => {
                    advance_to(root, &mut session, &target, recorded, reason.is_some())?
                }
                None => {
                    let from = session.stage.current.clone();
                    let (mut applied, read) =
                        move_forward(root, &mut session, "advance", recorded, None)?;
                    if unattended_step(&session, &from, applied["gate"].as_str()) {
                        applied["unattended"] = json!([from]);
                    }
                    (applied, read)
                }
            };
            // REQ-cli-031: the move into done names every plan or accept passed with no
            // human decision, by this move or an earlier one.
            if applied["to"].as_str() == Some("done") {
                let now: Vec<String> = applied["unattended"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .map(String::from)
                    .collect();
                let stages: Vec<&str> = ["plan", "accept"]
                    .into_iter()
                    .filter(|stage| earlier.iter().chain(&now).any(|passed| passed == stage))
                    .collect();
                if !stages.is_empty() {
                    applied["unattended"] = json!(stages);
                }
            }
            Some(applied)
        }
        StageCommand::Skip { reason } => {
            ensure_text("reason", &reason)?;
            Some(move_forward(root, &mut session, "skip", Some(&reason), None)?.0)
        }
        StageCommand::Iterate { note } => {
            ensure_text("note", &note)?;
            ensure_active(&session)?;
            let stage = session.stage.current.clone();
            log_transition(
                root,
                &mut session,
                "iterate",
                (&stage, &stage),
                Some(&note),
                None,
                vec![],
            )?;
            session.stage.iteration += 1;
            Some(json!({"kind": "iterate", "stage": stage, "iteration": session.stage.iteration}))
        }
        StageCommand::Backfill {
            at,
            commit,
            quote,
            note,
        } => {
            if let Some(note) = &note {
                ensure_text("note", note)?;
            }
            let backfill = backfill_evidence(root, &at, &commit, &quote)?;
            let (applied, _) = move_forward(
                root,
                &mut session,
                "advance",
                note.as_deref(),
                Some(backfill),
            )?;
            Some(applied)
        }
        StageCommand::Back { to, reason } => {
            Some(move_back(root, &mut session, "back", &to, &reason)?)
        }
        StageCommand::Reset { to, reason } => {
            Some(move_back(root, &mut session, "reset", &to, &reason)?)
        }
        StageCommand::Pause { reason } => {
            ensure_text("reason", &reason)?;
            ensure_active(&session)?;
            let stage = session.stage.current.clone();
            log_transition(
                root,
                &mut session,
                "pause",
                (&stage, &stage),
                Some(&reason),
                None,
                vec![],
            )?;
            session.stage.status = "paused".into();
            Some(json!({"kind": "pause", "stage": stage}))
        }
        StageCommand::Resume => {
            ensure!(session.stage.status == "paused", "the stage is not paused");
            let stage = session.stage.current.clone();
            log_transition(
                root,
                &mut session,
                "resume",
                (&stage, &stage),
                None,
                None,
                vec![],
            )?;
            session.stage.status = "active".into();
            Some(json!({
                "kind": "resume",
                "stage": stage,
                "check": "Run `chough next --environment <env>` to re-check native state and evidence freshness before continuing."
            }))
        }
        StageCommand::Enter { stage, reason } => {
            ensure_text("reason", &reason)?;
            ensure_active(&session)?;
            let from = session.stage.current.clone();
            if stage == "release" {
                ensure!(
                    from == "done",
                    "release is entered from done, after native archive and merge"
                );
                let authority = prefs::authorized(root, &session, "release")?.ok_or_else(|| {
                    anyhow::anyhow!(
                        "release is not authorized: it needs a request from the human recorded with `chough consent grant release --source <their words>` or a standing `chough pref set release standing --source <...>`"
                    )
                })?;
                log_transition(
                    root,
                    &mut session,
                    "enter",
                    (&from, "release"),
                    Some(&reason),
                    Some(&authority),
                    vec![],
                )?;
                session.stage.current = "release".into();
                session.stage.iteration = 1;
                Some(
                    json!({"kind": "enter", "from": from, "to": "release", "authority": authority}),
                )
            } else {
                ensure!(
                    is_side(&stage),
                    "{} is not a side stage",
                    crate::leaks::shown("stage", &stage)
                );
                ensure!(from != stage, "already in {stage}");
                ensure!(
                    session.stage.callers.len() < 4,
                    "side stages nest at most 4 deep"
                );
                let mut authority = None;
                if stage == "validate" {
                    authority = prefs::authorized(root, &session, "repeat-validation")?
                        .or(prefs::authorized(root, &session, "monitoring")?);
                    ensure!(
                        authority.is_some(),
                        "validate is optional: it needs a run consent or a standing preference for repeat-validation or monitoring"
                    );
                }
                log_transition(
                    root,
                    &mut session,
                    "enter",
                    (&from, &stage),
                    Some(&reason),
                    authority.as_deref(),
                    vec![],
                )?;
                session.stage.callers.push(Caller {
                    stage: from.clone(),
                    reason,
                });
                session.stage.current = stage.clone();
                session.stage.iteration = 1;
                Some(json!({"kind": "enter", "from": from, "to": stage}))
            }
        }
        StageCommand::Return { note } => {
            if let Some(note) = &note {
                ensure_text("note", note)?;
            }
            ensure_active(&session)?;
            let caller = session.stage.callers.last().cloned().ok_or_else(|| {
                anyhow::anyhow!(
                    "{} is not a side stage with a caller",
                    session.stage.current
                )
            })?;
            let mut gate_label = None;
            if let Some(gate) = destination_gate(root, &session, &caller.stage)? {
                ensure!(
                    gate.allowed,
                    "return refused ({}): {}; `chough stage reset --to <stage> --reason \"<why>\"` moves elsewhere",
                    gate.label,
                    gate.detail
                );
                gate_label = Some(gate.label);
            }
            session.stage.callers.pop();
            let from = session.stage.current.clone();
            log_transition(
                root,
                &mut session,
                "return",
                (&from, &caller.stage),
                note.as_deref(),
                gate_label.as_deref(),
                vec![],
            )?;
            session.stage.current = caller.stage.clone();
            session.stage.iteration = 1;
            Some(json!({"kind": "return", "from": from, "to": caller.stage}))
        }
    };
    if applied.is_some() {
        save_checkpoint(root, &mut session)?;
        // REQ-cli-060: the findings are recorded, so the baseline is the records now; a
        // failed baseline write never undoes the move.
        if let Err(error) = crate::direct_writes::settle(root, session.native_change.as_deref())
            && let Some(applied) = applied.as_mut()
        {
            applied["direct_writes"] = json!({"unknown": error.to_string()});
        }
    }
    // REQ-cli-041 (KNOW-13): after the move into done is saved, trim old proof; the
    // result is reported and never undoes the move.
    if let Some(applied) = applied
        .as_mut()
        .filter(|applied| applied["kind"] == "advance" && applied["to"] == "done")
    {
        // REQ-history-006 (DRIVE-13, #155): the session archives itself in its own change
        // and the active pointer is cleared; never undoes the move.
        let from = applied["from"].as_str().unwrap_or_default().to_string();
        applied["session_archive"] = crate::sessions::archive_at_done(root, &session, &from);
        // REQ-records-011: then its journal post; the librarian refreshes the vault at
        // release, not here, so neither undoes the move.
        if applied["session_archive"]["status"] == "archived"
            && let Some(id) = applied["session_archive"]["id"]
                .as_str()
                .map(str::to_string)
        {
            applied["journal_post"] = crate::journal::post_for_done(root, &id);
            if applied["session_archive"]["kept"]
                .as_array()
                .is_some_and(|kept| !kept.is_empty())
            {
                applied["finish_archive"] = json!(format!(
                    "commit the archived story and journal post, then run `chough doctor --fix --session {id}`"
                ));
            }
        }
        applied["librarian_index"] = crate::library::refresh_at_done(root);
    }
    report(root, &session, applied, as_json)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// REQ-history-002 (#506): `holds` and `drives` are kept on gate-opened and
    /// gate-moved entries and refused on every other kind.
    #[test]
    fn holds_and_drives_belong_to_gate_opened_and_gate_moved() {
        let entry = |kind: &str| Transition {
            schema_version: 1,
            at_unix_seconds: 0,
            kind: kind.into(),
            from: "intent".into(),
            to: "intent".into(),
            reason: Some("Review".into()),
            gate: None,
            revision: None,
            refresh: vec![],
            backfill: None,
            relayed_by: None,
            direct_write: None,
            actor: None,
            holds: Some("accept".into()),
            drives: Some("review".into()),
            corrects: None,
            withdrawn: None,
        };
        assert!(is_kind(GATE_MOVED));
        validate_records(&entry(GATE_OPENED)).unwrap();
        validate_records(&entry(GATE_MOVED)).unwrap();
        let refused = validate_records(&entry(GATE_CLOSED))
            .unwrap_err()
            .to_string();
        assert!(
            refused.contains("only allowed on gate-opened and gate-moved"),
            "{refused}"
        );
        let mut moved = entry(GATE_MOVED);
        moved.holds = Some("later".into());
        assert!(validate_records(&moved).is_err());
    }

    const DELTA: &str = "## ADDED\n\n### REQUIREMENT REQ-cli-090\n\nThe helper SHALL do it.\n";

    /// REQ-cli-073: SpecSync's canonical semantic-delta headings (`## Added`,
    /// `## Modified` — docs/HLD.md:882) resolve requirement links exactly like
    /// the older all-caps spelling.
    #[test]
    fn added_and_modified_accepts_canonical_heading_case() {
        let canonical = "## Added\n\n### REQUIREMENT REQ-core-50\n\nThe slice SHALL ship.\n\n## Modified\n\n### REQUIREMENT REQ-cli-071\n\nThe wrapper SHALL record it.\n";
        let (added, modified) = added_and_modified(canonical);
        assert!(
            added.contains("REQ-core-50"),
            "canonical ## Added resolves: {added:?}"
        );
        assert!(
            modified.contains("REQ-cli-071"),
            "canonical ## Modified resolves: {modified:?}"
        );
        let legacy = "## ADDED\n\n### REQUIREMENT REQ-core-50\n\nThe slice SHALL ship.\n\n## MODIFIED\n\n### REQUIREMENT REQ-cli-071\n\nThe wrapper SHALL record it.\n";
        let (added, modified) = added_and_modified(legacy);
        assert!(
            added.contains("REQ-core-50"),
            "legacy ## ADDED still resolves: {added:?}"
        );
        assert!(
            modified.contains("REQ-cli-071"),
            "legacy ## MODIFIED still resolves: {modified:?}"
        );
        // A requirement under neither operation section resolves as nothing.
        let removed = "## Removed\n\n### REQUIREMENT REQ-old-1\n\nGone.\n";
        let (added, modified) = added_and_modified(removed);
        assert!(added.is_empty() && modified.is_empty());
    }

    /// The guard's own digest matches every digest SpecSync recorded in this
    /// repository's archive, on every platform.
    #[test]
    fn product_digests_match_every_archived_approval() {
        let archive = Path::new(env!("CARGO_MANIFEST_DIR")).join(".specsync/archive/changes");
        let mut compared = 0;
        for entry in std::fs::read_dir(&archive).unwrap() {
            let directory = entry.unwrap().path();
            let ledger: Value =
                serde_json::from_slice(&std::fs::read(directory.join("approvals.json")).unwrap())
                    .unwrap();
            let approval = ledger["approvals"]
                .as_array()
                .unwrap()
                .iter()
                .rev()
                .find(|approval| approval["gate"] == "definition")
                .unwrap();
            for (module, digest) in approval["approved_delta_digests"].as_object().unwrap() {
                let body = std::fs::read(directory.join(format!("deltas/{module}.md"))).unwrap();
                assert_eq!(delta_digest(module, &body), digest.as_str().unwrap());
                compared += 1;
            }
        }
        assert!(compared >= 7, "only {compared} archived digests compared");
    }

    fn deltas(root: &Path, affected: &[&str], approval: Value) -> Deltas {
        let directory = root.join(".specsync/changes/guarded");
        std::fs::create_dir_all(directory.join("deltas")).unwrap();
        std::fs::write(
            directory.join("approvals.json"),
            json!({"approvals": [approval]}).to_string(),
        )
        .unwrap();
        let status = json!({"change": {"affected_specs": affected, "no_spec_change": false}});
        approved_deltas(root, "guarded", &status)
    }

    /// The guard's comparison, on every platform: matching deltas, including after a
    /// line-ending-only edit and for names SpecSync accepts, pass; edits, deletions and
    /// approvals without digests do not; a path-like module name is never read.
    #[test]
    fn approved_deltas_compare_on_every_platform() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        let delta =
            |module: &str| root.join(format!(".specsync/changes/guarded/deltas/{module}.md"));
        let modules = ["cli", "a.b", "Módulo"];
        let mut digests = serde_json::Map::new();
        for module in modules {
            digests.insert(module.into(), json!(delta_digest(module, DELTA.as_bytes())));
        }
        let approval = json!({"gate": "definition", "approved_delta_digests": digests});
        std::fs::create_dir_all(root.join(".specsync/changes/guarded/deltas")).unwrap();
        for module in modules {
            std::fs::write(delta(module), DELTA).unwrap();
        }
        assert!(matches!(
            deltas(root, &modules, approval.clone()),
            Deltas::Unchanged(found) if found.len() == 3
        ));
        std::fs::write(delta("a.b"), DELTA.replace('\n', "\r\n")).unwrap();
        assert!(matches!(
            deltas(root, &modules, approval.clone()),
            Deltas::Unchanged(_)
        ));
        std::fs::write(delta("a.b"), format!("{DELTA}More.\n")).unwrap();
        assert!(matches!(
            deltas(root, &modules, approval.clone()),
            Deltas::Changed(found) if found == ["a.b (edited)"]
        ));
        std::fs::remove_file(delta("a.b")).unwrap();
        assert!(matches!(
            deltas(root, &modules, approval.clone()),
            Deltas::Changed(found) if found == ["a.b (deleted)"]
        ));
        assert!(matches!(
            deltas(root, &["cli"], json!({"gate": "definition"})),
            Deltas::Unrecorded(_)
        ));
        for name in [
            "../cli",
            "a/b",
            "a\\b",
            ".",
            "..",
            "trailing.",
            " cli",
            "CON",
            "com1.x",
            "a:b",
        ] {
            assert!(!module_name(name), "{name}");
            assert!(matches!(
                deltas(root, &[name], approval.clone()),
                Deltas::Unverifiable(_)
            ));
        }
        for name in ["cli", "a.b", "Módulo", "v2", "auth-service", "user_profile"] {
            assert!(module_name(name), "{name}");
        }
        assert!(module_name(&"m".repeat(247)) && !module_name(&"m".repeat(248)));
    }

    #[test]
    fn note_matches_decision_is_anchored_to_structured_formats() {
        let relay = "relayed=pi chat; decided-by=Alice; words=Approve the scope; where=orc tab; recorded-by=bot";
        assert!(note_matches_decision(relay, "Approve the scope", "orc tab"));
        assert!(!note_matches_decision(relay, "Approve", "orc tab"));
        assert!(!note_matches_decision(relay, "Approve the scope", "orc"));

        // Quoting another decision inside trailing note= must not match.
        let relay_quoted = "relayed=pi chat; decided-by=Alice; words=Hold; where=chat; recorded-by=bot; note=words=Approve; where=orc tab";
        assert!(!note_matches_decision(relay_quoted, "Approve", "orc tab"));

        let gate = "Approved by Alice at the Chough gate \"Scope\": \"Approve\" (chat). Relayed and recorded by bot at 2026-12-17T00:00:00Z through chough checkpoint --close-gate; a relayed claim, not authenticated.";
        assert!(note_matches_decision(gate, "Approve", "chat"));
        assert!(!note_matches_decision(gate, "Approv", "chat"));

        // Unanchored / quoted gate approval text must not match.
        let spoofed = "Freeform note quoting: \"Approve\" (chat). Relayed and recorded by bot";
        assert!(!note_matches_decision(spoofed, "Approve", "chat"));
        let nested = "Approved by Alice at the Chough gate \"Scope\": \"Re-approve quoting: \\\"Approve\\\" (chat). Relayed and recorded by bot\" (later). Relayed and recorded by bot at 2026-12-17T00:00:00Z through chough checkpoint --close-gate; a relayed claim, not authenticated.";
        assert!(!note_matches_decision(nested, "Approve", "chat"));
    }
}
