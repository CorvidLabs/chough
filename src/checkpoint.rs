//! The canonical checkpoint: the front matter of the active session's `session.md`
//! (REQ-cli-037, REQ-records-004). A 0.5.x `.chough/session.json` is not read; it
//! names `chough migrate`.

use crate::records::{
    CHANGE_ID_LIMIT, ensure_text, local_path, native_json, print_json, read_bounded_record,
    valid_change_id, valid_name, write_replace_bounded,
};
use crate::records::{valid_criterion_id, valid_module_name, valid_reference_id};
use crate::stage;
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

pub(super) const SESSION: &str = ".chough/session.json";
/// How long a writer waits for another Chough command to release the checkpoint.
#[cfg(not(test))]
const LOCK_WAIT: Duration = Duration::from_secs(30);
#[cfg(test)]
const LOCK_WAIT: Duration = Duration::from_millis(300);
const LOCK_POLL: Duration = Duration::from_millis(25);
const MAX_CALLERS: usize = 4;
const MAX_ITEMS: usize = 200;
/// Byte bound of every checkpoint (1 MiB, DRIVE-14: chosen from measured use on
/// 2026-11-05); other records keep the 64 KiB bound.
pub(super) const SESSION_LIMIT: u64 = 1_048_576;
/// Bound of the checkpoint `observations` list; other checkpoint lists keep `MAX_ITEMS`.
const MAX_OBSERVATIONS: usize = 400;

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Caller {
    pub(super) stage: String,
    pub(super) reason: String,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct StageState {
    pub(super) current: String,
    pub(super) status: String,
    #[serde(default)]
    pub(super) callers: Vec<Caller>,
    #[serde(default = "first_iteration")]
    pub(super) iteration: u32,
}

fn first_iteration() -> u32 {
    1
}

#[derive(Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct References {
    #[serde(default)]
    pub(super) criteria: Vec<String>,
    #[serde(default)]
    pub(super) requirements: Vec<String>,
    #[serde(default)]
    pub(super) cases: Vec<String>,
    #[serde(default)]
    pub(super) design: Vec<String>,
    #[serde(default)]
    pub(super) files: Vec<String>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Consent {
    pub(super) key: String,
    pub(super) source: String,
    pub(super) objective: String,
    pub(super) granted_at_unix_seconds: u64,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Checkpoint {
    pub(super) schema_version: u32,
    pub(super) objective: String,
    #[serde(default)]
    pub(super) intent_scope: String,
    #[serde(default)]
    pub(super) modules: Vec<String>,
    pub(super) stage: StageState,
    #[serde(default)]
    pub(super) native_change: Option<String>,
    /// Why this session's work needs no native change, when it recorded that
    /// (REQ-cli-007, #281); never set together with `native_change`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(super) no_native_change: Option<String>,
    #[serde(default)]
    pub(super) references: References,
    #[serde(default)]
    pub(super) decisions: Vec<String>,
    #[serde(default)]
    pub(super) open_questions: Vec<String>,
    #[serde(default)]
    pub(super) completed: Vec<String>,
    #[serde(default)]
    pub(super) observations: Vec<String>,
    #[serde(default)]
    pub(super) bugs: Vec<String>,
    #[serde(default)]
    pub(super) blockers: Vec<String>,
    #[serde(default)]
    pub(super) awaiting_human: Vec<String>,
    #[serde(default)]
    pub(super) run_consents: Vec<Consent>,
    pub(super) next_action: String,
    /// The session record's ID, aliases, pull request and gate details (REQ-records-004).
    #[serde(skip)]
    pub(super) meta: crate::session_md::Meta,
    /// The record this checkpoint was read from, so a save keeps every byte a person or
    /// agent wrote and every key Chough does not know (REQ-records-001).
    #[serde(skip)]
    pub(super) source: Option<crate::markdown::Record>,
    /// Transitions to append to the Timeline in the next save (REQ-history-002).
    #[serde(skip)]
    pub(super) pending: Vec<crate::stage::Transition>,
    /// For a save: each referenced observation's entry, as a link relative to the
    /// session folder with its claim, for its What was verified line (REQ-records-004).
    #[serde(skip)]
    pub(super) evidence_links: std::collections::BTreeMap<String, (String, String)>,
    /// For a save: the answer each question resolved now was given (REQ-records-004).
    #[serde(skip)]
    pub(super) answers: std::collections::BTreeMap<String, String>,
}

/// A readable session.
pub(super) enum Session {
    V2(Box<Checkpoint>),
}

impl Session {
    pub(super) fn objective(&self) -> &str {
        match self {
            Self::V2(session) => &session.objective,
        }
    }

    pub(super) fn intent_scope(&self) -> &str {
        match self {
            Self::V2(session) => &session.intent_scope,
        }
    }

    pub(super) fn modules(&self) -> &[String] {
        match self {
            Self::V2(session) => &session.modules,
        }
    }

    pub(super) fn next_action(&self) -> &str {
        match self {
            Self::V2(session) => &session.next_action,
        }
    }

    pub(super) fn to_value(&self) -> Result<Value> {
        Ok(match self {
            Self::V2(session) => serde_json::to_value(session.as_ref())?,
        })
    }
}

pub(super) fn new_checkpoint(
    objective: String,
    intent_scope: String,
    modules: Vec<String>,
) -> Checkpoint {
    Checkpoint {
        schema_version: 2,
        objective,
        intent_scope,
        modules,
        stage: StageState {
            current: "intent".into(),
            status: "active".into(),
            callers: vec![],
            iteration: 1,
        },
        native_change: None,
        no_native_change: None,
        references: References::default(),
        decisions: vec![],
        open_questions: vec![],
        completed: vec![],
        observations: vec![],
        bugs: vec![],
        blockers: vec![],
        awaiting_human: vec![],
        run_consents: vec![],
        next_action: "Read scoped intent and native status, then choose the next action within the authorized scope.".into(),
        meta: crate::session_md::Meta::default(),
        source: None,
        pending: vec![],
        evidence_links: Default::default(),
        answers: Default::default(),
    }
}

fn validate_common(objective: &str, modules: &[String]) -> Result<()> {
    ensure!(
        !objective.trim().is_empty(),
        "session objective must not be blank"
    );
    ensure!(
        modules.iter().all(|module| valid_module_name(module)),
        "invalid session module name: use a module ID SpecSync accepts, such as chat.service"
    );
    ensure!(
        modules.len() <= 16,
        "select at most 16 modules for focused context"
    );
    Ok(())
}

fn ensure_ids(label: &str, values: &[String], limit: usize) -> Result<()> {
    ensure!(values.len() <= limit, "too many {label} (limit {limit})");
    // HI owns criterion IDs and SpecSync owns module IDs, which requirement and case IDs
    // embed, so each accepts exactly what its owner accepts (DRIVE-1).
    let valid: fn(&str) -> bool = match label {
        "criterion" => valid_criterion_id,
        "requirement" | "case" => valid_reference_id,
        _ => valid_name,
    };
    for value in values {
        ensure!(
            valid(value),
            "invalid {label} ID: {}",
            crate::leaks::shown(&format!("{label} ID"), value)
        );
    }
    Ok(())
}

fn ensure_paths(label: &str, values: &[String]) -> Result<()> {
    ensure!(values.len() <= MAX_ITEMS, "too many {label}");
    for value in values {
        let path = Path::new(value);
        ensure!(
            !value.is_empty()
                && path
                    .components()
                    .all(|part| matches!(part, std::path::Component::Normal(_))),
            "{label} paths must be project-relative without traversal: {value}"
        );
    }
    Ok(())
}

pub(super) fn validate_v2(session: &Checkpoint) -> Result<()> {
    validate_as(session, false)
}

/// As [`validate_v2`]; `story` also accepts the stage status `archived` that an archived
/// story's front matter gives (REQ-history-006). A session is never saved with it.
fn validate_as(session: &Checkpoint, story: bool) -> Result<()> {
    ensure!(
        session.schema_version == 2,
        "unsupported session schema_version"
    );
    validate_common(&session.objective, &session.modules)?;
    ensure!(
        stage::is_stage(&session.stage.current),
        "unknown stage: {}",
        crate::leaks::shown("stage", &session.stage.current)
    );
    ensure!(
        matches!(session.stage.status.as_str(), "active" | "paused")
            || (story && session.stage.status == crate::sessions::ARCHIVED_STATUS),
        "stage status must be active or paused"
    );
    ensure!(session.stage.iteration >= 1, "stage iteration starts at 1");
    ensure!(
        session.stage.callers.len() <= MAX_CALLERS,
        "side stages nest at most {MAX_CALLERS} deep"
    );
    for caller in &session.stage.callers {
        ensure!(
            stage::is_stage(&caller.stage),
            "unknown caller stage: {}",
            crate::leaks::shown("stage", &caller.stage)
        );
    }
    ensure!(
        stage::is_side(&session.stage.current) || session.stage.callers.is_empty(),
        "only a side stage can have callers"
    );
    if let Some(change) = &session.native_change {
        ensure!(
            valid_change_id(change),
            "invalid native change ID: {}",
            crate::leaks::shown("native change ID", change)
        );
    }
    // REQ-cli-007 (#401): the same rules as `checkpoint --no-native-change`, on every
    // read and every save, so a hand edit of the file cannot allow the ungated move.
    if let Some(reason) = &session.no_native_change {
        let reason = reason.trim();
        ensure!(
            !reason.is_empty(),
            "no_native_change holds no reason: write the real reason in its place, or remove the no_native_change line"
        );
        ensure!(
            !(reason.starts_with('<') && reason.ends_with('>')),
            "no_native_change holds a placeholder: write the real reason in its place, or remove the no_native_change line"
        );
        ensure!(
            session.native_change.is_none(),
            "no_native_change and native_change are both recorded: remove one of the two lines"
        );
    }
    ensure_ids("criterion", &session.references.criteria, MAX_ITEMS)?;
    ensure_ids("requirement", &session.references.requirements, MAX_ITEMS)?;
    ensure_ids("case", &session.references.cases, MAX_ITEMS)?;
    ensure_ids("observation", &session.observations, MAX_OBSERVATIONS)?;
    ensure_ids("bug", &session.bugs, MAX_ITEMS)?;
    ensure_paths("design", &session.references.design)?;
    ensure_paths("file", &session.references.files)?;
    for list in [
        &session.decisions,
        &session.open_questions,
        &session.completed,
        &session.blockers,
        &session.awaiting_human,
    ] {
        ensure!(list.len() <= MAX_ITEMS, "too many checkpoint entries");
    }
    ensure!(
        session.run_consents.len() <= MAX_ITEMS,
        "too many run consents"
    );
    for consent in &session.run_consents {
        ensure!(valid_name(&consent.key), "invalid consent key");
    }
    ensure!(
        serde_json::to_vec(session)?.len() as u64 <= SESSION_LIMIT,
        "session exceeds {SESSION_LIMIT} bytes"
    );
    Ok(())
}

/// Read the session record at `relative` from `content`.
pub(super) fn parse(relative: &str, content: &str) -> Result<Session> {
    let session = crate::session_md::read(relative, content)?;
    validate_as(&session, crate::sessions::is_story(relative))?;
    Ok(Session::V2(Box::new(session)))
}

pub(super) fn read_session(root: &Path) -> Result<Session> {
    let relative = crate::sessions::checkpoint_path(root)?;
    let path = local_path(root, &relative)?;
    if !path.exists() {
        return Err(anyhow::anyhow!("{relative} does not exist"))
            .context("run `chough session new <key>` first");
    }
    read_bounded_record(&path, SESSION_LIMIT)
        .and_then(|content| parse(&relative, &content))
        .with_context(|| crate::sessions::shelve_hint(&relative))
}

/// Refuse a write that adds an observation reference while the active session's
/// `observations` list is at its bound, before the write runs or writes anything
/// (REQ-cli-032): `cases run`, `cases record` and `evidence add` call it first. A
/// session that already holds a value its save would refuse as a leak, such as a path
/// written before #268, refuses here too, so no entry is written for a save that cannot
/// happen (REQ-records-006).
pub(super) fn observation_room(root: &Path) -> Result<()> {
    // REQ-cli-069: refused before the entry is written, while `.chough/` is mid-conflict.
    crate::doctor::refuse_if_unmerged(root)?;
    let Session::V2(session) = read_session(root)?;
    if session.observations.len() >= MAX_OBSERVATIONS {
        bail!(observations_full(root, session.observations.len(), 1)?);
    }
    guard_leaks(&mut (*session).clone(), "", Kept::All)?;
    Ok(())
}

/// The refusal at the observation bound, naming the bound and the recovery
/// `chough session shelve <id>` (REQ-cli-032).
fn observations_full(root: &Path, held: usize, adding: usize) -> Result<String> {
    let relative = crate::sessions::checkpoint_path(root)?;
    let id = crate::sessions::id_of(&relative).unwrap_or_else(|| "<id>".into());
    Ok(format!(
        "refused: the session {id} references {held} observations and this would add {adding}, past its bound (limit {MAX_OBSERVATIONS}); nothing was run or written. Set the session aside with `chough session shelve {id}`, then start the next with `chough session new <key>`"
    ))
}

/// The project's checkpoint writer lock (issues 62 and 83, DRIVE-11): the
/// never-replaced file `.chough/local/checkpoint.lock`, which names the process that
/// holds it (REQ-cli-040, #132). `.chough/local/` holds a
/// `.gitignore` of `*` (written here when missing, create-only), so the lock is never a
/// managed record or a source change, and every Chough process working on the project
/// uses this one file whatever its temporary directory.
fn checkpoint_lock_path(root: &Path) -> Result<PathBuf> {
    let ignore = local_path(root, ".chough/local/.gitignore")?;
    fs::create_dir_all(
        ignore
            .parent()
            .context("the lock directory has no parent")?,
    )?;
    if !ignore.exists() {
        // Whole or not at all, never replacing one, and a writer that loses the race to
        // create it carries on (#94 review), through the create-new every new record uses,
        // which needs no hard link, so a volume without them, such as exFAT, works (#424).
        crate::records::write_new_bytes(root, ".chough/local/.gitignore", b"*\n")
            .context("creating .chough/local/.gitignore")?;
    }
    local_path(root, ".chough/local/checkpoint.lock")
}

/// Locks this process holds, by lock path; each is released when the process exits or
/// is killed, so a killed writer never leaves a stale lock.
static HELD_LOCKS: Mutex<Vec<(PathBuf, fs::File)>> = Mutex::new(Vec::new());

/// Take the checkpoint writer lock for the rest of this process (issue 62), so every
/// read-modify-write of `.chough/session.json` applies its change to the latest
/// checkpoint. A repeated call is a no-op. After waiting `LOCK_WAIT` it refuses with
/// nothing saved. Taking the lock removes nothing: `save_checkpoint` removes session
/// temps left by killed writers once it holds the lock (issue 64), so a read-only
/// command that takes the lock leaves them in place. `init` takes no lock: it writes a new session that must not
/// exist yet, so the first writer after it creates the lock file.
/// Whether this command only reads (REQ-cli-069). Such a command may take the writer
/// lock to read a consistent checkpoint, but writes nothing, so a merge or rebase in
/// progress does not refuse it.
static READS_ONLY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Mark this command as one that only reads (REQ-cli-069).
pub(super) fn reads_only() {
    READS_ONLY.store(true, std::sync::atomic::Ordering::Relaxed);
}

pub(super) fn lock_checkpoint(root: &Path) -> Result<()> {
    lock_writing(root, None)
}

/// `lock_checkpoint`, but a busy refusal names `target` (#352 s3): a bug or journal
/// writer names the folder it writes, not a session checkpoint it never touches.
pub(super) fn lock_checkpoint_writing(root: &Path, target: &str) -> Result<()> {
    lock_writing(root, Some(target))
}

/// The file a busy refusal names (#83, #352 s3): the writer's own target when it named
/// one, else the checkpoint it would write, else the checkpoint in general.
fn busy_target(root: &Path, named: Option<&str>) -> String {
    named
        .map(str::to_owned)
        .or_else(|| crate::sessions::checkpoint_path(root).ok())
        .unwrap_or_else(|| "the checkpoint".into())
}

fn lock_writing(root: &Path, named: Option<&str>) -> Result<()> {
    let path = checkpoint_lock_path(root)?;
    let mut held = HELD_LOCKS.lock().unwrap_or_else(PoisonError::into_inner);
    if held.iter().any(|(locked, _)| *locked == path) {
        return Ok(());
    }
    // REQ-cli-069: every record writer takes this lock before it writes, so a path
    // under `.chough/` left unmerged by a merge or rebase refuses the write here; a
    // command that only reads, though it takes the lock to read, still runs.
    if !READS_ONLY.load(std::sync::atomic::Ordering::Relaxed) {
        crate::doctor::refuse_if_unmerged(root)?;
    }
    let file = match OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&path)
    {
        // Another account may own the lock file; a shared read handle still locks.
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => {
            OpenOptions::new().read(true).open(&path)
        }
        opened => opened,
    }
    .with_context(|| format!("opening the checkpoint lock {}", path.display()))?;
    let started = Instant::now();
    loop {
        match <fs::File as fs4::FileExt>::try_lock(&file) {
            Ok(()) => {
                // REQ-cli-040 (#132): name this writer in the lock file. A lock file
                // another account owns is open read-only and keeps its holder unnamed.
                let _ = crate::records::record_lock_holder(&file);
                crate::records::trace_lock_wait(started);
                break;
            }
            Err(fs4::TryLockError::WouldBlock) if started.elapsed() < LOCK_WAIT => {
                std::thread::sleep(LOCK_POLL);
            }
            Err(fs4::TryLockError::WouldBlock) => {
                // Name the file this command would write (#83); a writer that named
                // its own target keeps that name (#352 s3). It refuses right after,
                // so resolving, and pinning, the checkpoint here changes nothing.
                let target = busy_target(root, named);
                crate::records::trace_lock_wait(started);
                bail!(
                    "refused:checkpoint-busy: another Chough command is changing {target} and did not finish within {} ({}); nothing was saved. Rerun when it finishes.",
                    crate::records::wait_text(LOCK_WAIT),
                    crate::records::lock_holder_text(crate::records::lock_holder(&path))
                )
            }
            Err(fs4::TryLockError::Error(error)) => {
                return Err(error)
                    .with_context(|| format!("locking the checkpoint lock {}", path.display()));
            }
        }
    }
    held.push((path, file));
    drop(held);
    crate::migrate::ensure_migrated_under_lock(root)
}

/// Remove `.chough/.session.json.<pid>.tmp` files: the temps `save_checkpoint` writes
/// before its rename. Every writer holds the checkpoint lock through that rename, so a
/// temp seen while holding the lock was left by a writer that was killed before it
/// saved (issue 64). Its update was never saved or reported, so the session is not
/// changed. Only regular files with exactly that name directly in `.chough/` go.
fn remove_orphaned_session_temps(root: &Path) -> Result<()> {
    let session = local_path(root, SESSION)?;
    let directory = session.parent().context("session has no parent")?;
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error.into()),
    };
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };
        let orphan = name
            .strip_prefix(".session.json.")
            .and_then(|rest| rest.strip_suffix(".tmp"))
            .is_some_and(|pid| !pid.is_empty() && pid.bytes().all(|byte| byte.is_ascii_digit()));
        if !orphan || !entry.file_type()?.is_file() {
            continue;
        }
        let bytes = entry.metadata().map_or(0, |metadata| metadata.len());
        fs::remove_file(entry.path()).with_context(|| format!("removing .chough/{name}"))?;
        eprintln!(
            "chough: removed .chough/{name} ({bytes} bytes), left by a checkpoint write that was stopped before it saved; {SESSION} was not changed by it"
        );
    }
    crate::sessions::remove_orphaned_temps(root)
}

/// Release every checkpoint writer lock this process holds. A long command that saves
/// between waits, a repeated validation run, calls it before it waits, so another
/// command can write meanwhile (REQ-cli-040); its next save takes the lock again before
/// it reads, so it never saves on a stale read. Nothing this process read before the
/// release may be saved after it.
pub(super) fn release_checkpoint_locks() {
    HELD_LOCKS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clear();
}

/// Take the checkpoint writer lock before a read-modify-write, in either mode: when
/// `.chough/session.json` exists or, in sessions mode (REQ-cli-037), when
/// `.chough/sessions/` exists, so a save never lands on a stale read and `session
/// adopt` cannot run between a legacy writer's read and its save. It is taken before
/// the checkpoint path is resolved, so the mode is read under the lock. Without
/// either there is no checkpoint to update.
pub(super) fn lock_for_update(root: &Path) -> Result<()> {
    if crate::sessions::enabled(root)? {
        lock_checkpoint(root)?;
    }
    Ok(())
}

/// Read a schema 2 checkpoint for a command that changes workflow state, holding the
/// checkpoint writer lock from before the read until the process exits.
pub(super) fn read_checkpoint(root: &Path) -> Result<Checkpoint> {
    lock_for_update(root)?;
    read_checkpoint_unlocked(root)
}

/// Read a schema 2 checkpoint without taking the writer lock, for a command that only
/// reads workflow state and may run for a long time (a repeated validation run checks
/// for a pause between attempts and must not block writers while it waits).
pub(super) fn read_checkpoint_unlocked(root: &Path) -> Result<Checkpoint> {
    match read_session(root)? {
        Session::V2(session) => Ok(*session),
    }
}

/// The pull request `value` names (REQ-cli-007, #353): a positive whole number written
/// without a sign or leading zero, after at most one `#`, which is dropped, or an
/// `http://` or `https://` URL with a host and none of white space, `(`, `)`, `[`, `]`,
/// `<`, `>`, a quote, a backtick or a backslash; `None` for anything else.
pub(super) fn pull_request(value: &str) -> Option<String> {
    let number = value.strip_prefix('#').unwrap_or(value);
    if !number.is_empty()
        && number.bytes().all(|byte| byte.is_ascii_digit())
        && !number.starts_with('0')
    {
        return Some(number.to_string());
    }
    let rest = value
        .strip_prefix("https://")
        .or_else(|| value.strip_prefix("http://"))?;
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    let clean = !value.chars().any(|character| {
        character.is_whitespace() || character.is_control() || "()[]<>\"'`\\".contains(character)
    });
    (clean && !host.is_empty()).then(|| value.to_string())
}

/// The pull request as the session record writes it (REQ-cli-007, #353): double-quoted,
/// since a YAML reader takes a number as other than text; an empty one stays out of a
/// record `--pr ""` cleared it from (`stored` holds no `pr`), while a session that never
/// set one keeps its `pr: ""`, which reads as none. Every session save renders through
/// [`render_counted`], so every writer of a session file keeps this form.
fn pr_as_written(
    record: &mut crate::markdown::Record,
    pr: &str,
    stored: Option<&crate::markdown::Record>,
) -> Result<()> {
    if !pr.is_empty() {
        return record.set_quoted("pr", pr);
    }
    if stored.is_some_and(|stored| stored.get("pr").is_none()) {
        record.remove("pr");
    }
    Ok(())
}

/// Which values a guard treats as already stored, so a control character in them never
/// refuses (REQ-records-016).
enum Kept<'a> {
    /// Every value: the session is checked as it stands, not written anew.
    All,
    /// The values of the stored record's front matter, besides its body text.
    From(&'a [String]),
}

/// Every value this checkpoint writes, checked for leaks or redacted under `--redact`
/// (REQ-records-006); returns how many matches were redacted. Prose a person wrote in
/// the body is theirs and is not rewritten.
fn guard_leaks(session: &mut Checkpoint, stored: &str, kept: Kept) -> Result<usize> {
    use crate::leaks::Local;
    // A value the stored body already holds is counted by the body's redaction, so a
    // stored leak a save redacts is counted once (#407).
    let guard = |local: &Local, field: &str, value: &mut String| -> Result<usize> {
        let original = value.clone();
        // A control character is refused only in a value this write adds: one the stored
        // record already holds, written by hand or by an earlier release, is escaped
        // when printed and never blocks a save (REQ-records-016).
        let held = match &kept {
            Kept::All => true,
            // Held only as a whole: a value the stored front matter holds, or a value
            // each of whose lines is a whole line of the stored body, with or without
            // its `- `. A fragment of a stored line is a value a person gives
            // (corvid-agent's review of #418).
            Kept::From(values) => {
                values.iter().any(|value| value == &original)
                    || (!original.is_empty()
                        && original.lines().all(|line| {
                            stored.lines().any(|stored| {
                                stored == line || stored.strip_prefix("- ") == Some(line)
                            })
                        }))
            }
        };
        let found = if held {
            crate::leaks::guard_kept(local, field, value)?
        } else {
            crate::leaks::guard(local, field, value)?
        };
        Ok(
            if found > 0 && !stored.is_empty() && stored.contains(original.as_str()) {
                0
            } else {
                found
            },
        )
    };
    let local = Local::current();
    let mut count = 0;
    count += guard(local, "objective", &mut session.objective)?;
    count += guard(local, "intent_scope", &mut session.intent_scope)?;
    count += guard(local, "next", &mut session.next_action)?;
    // REQ-records-006 (#281): the reason a session needs no native change is a written
    // value like the others.
    if let Some(reason) = &mut session.no_native_change {
        count += guard(local, "no_native_change", reason)?;
    }
    for (name, list) in [
        ("decision", &mut session.decisions),
        ("completed", &mut session.completed),
        ("question", &mut session.open_questions),
        ("blocker", &mut session.blockers),
        ("gate", &mut session.awaiting_human),
    ] {
        for value in list.iter_mut() {
            count += guard(local, name, value)?;
        }
    }
    // REQ-records-006 (#364): each answer to a question is a written value too.
    for answer in session.answers.values_mut() {
        count += guard(local, "answer", answer)?;
    }
    for consent in &mut session.run_consents {
        count += guard(local, "consent source", &mut consent.source)?;
        count += guard(local, "consent objective", &mut consent.objective)?;
    }
    // Every reference is a value Chough writes (#268). A path is redacted like any value
    // under `--redact`; an ID is only checked, since its ID form would not hold
    // `<redacted:<kind>>` and the session would no longer read.
    for (name, list) in [
        ("file", &mut session.references.files),
        ("design", &mut session.references.design),
    ] {
        for value in list.iter_mut() {
            count += guard(local, name, value)?;
        }
    }
    for (name, list) in [
        // A module name is an ID SpecSync reads, so it is checked, never redacted (#368).
        ("module", &session.modules),
        ("criterion", &session.references.criteria),
        ("requirement", &session.references.requirements),
        ("case", &session.references.cases),
        ("observation", &session.observations),
        ("bug", &session.bugs),
    ] {
        for value in list {
            check_id(local, &session.meta.id, name, value)?;
        }
    }
    if let Some(change) = &session.native_change {
        check_id(local, &session.meta.id, "native_change", change)?;
    }
    for alias in &mut session.meta.aliases {
        count += guard(local, "alias", alias)?;
    }
    count += guard(local, "pr", &mut session.meta.pr)?;
    count += guard(local, "title", &mut session.meta.title)?;
    for line in &mut session.meta.summary {
        count += guard(local, "summary", line)?;
    }
    for transition in &mut session.pending {
        if let Some(reason) = transition.reason.as_mut() {
            count += guard(local, "reason", reason)?;
        }
        if let Some(gate) = transition.gate.as_mut() {
            count += guard(local, "gate", gate)?;
        }
        if let Some(relay) = transition.relayed_by.as_mut() {
            count += guard(local, "decided_by", &mut relay.decided_by)?;
            count += guard(local, "words", &mut relay.words)?;
            count += guard(local, "where", &mut relay.place)?;
            count += guard(local, "recorded_by", &mut relay.recorded_by)?;
        }
        if let Some(backfill) = transition.backfill.as_mut() {
            count += guard(local, "quote", &mut backfill.quote)?;
        }
    }
    Ok(count)
}

/// Refuse an ID reference that leaks, under `--redact` too (REQ-records-006, #268): an
/// ID keeps its ID form, which `<redacted:<kind>>` would break, so the only fix is to
/// remove it. Names the field and the kinds, never the text.
fn check_id(local: &crate::leaks::Local, session: &str, field: &str, value: &str) -> Result<()> {
    let found = crate::leaks::find(local, value);
    if found.is_empty() {
        return Ok(());
    }
    let mut kinds: Vec<&str> = found.iter().map(|found| found.kind.name()).collect();
    kinds.sort_unstable();
    kinds.dedup();
    bail!(
        "refused:leak: {field} holds {}; an ID cannot be redacted, so remove it from this command, or, when the session already holds it, set the session aside with `chough session shelve {session}` and continue in `chough session new <key>` (#320); nothing was written",
        kinds.join(", ")
    )
}

/// The session record `session` saves as, within its bound (REQ-records-001), with
/// every value Chough writes checked for leaks first (REQ-records-006).
pub(super) fn render_checkpoint(session: &Checkpoint) -> Result<crate::markdown::Record> {
    render_counted(session).map(|(record, _)| record)
}

/// As [`render_checkpoint`], with how many leaks `--redact` replaced in it: each leak in
/// the stored body, replaced where it stands, and each in a value the body does not
/// already hold, so a stored leak is counted once, and a value an earlier write already
/// redacted, or text that only quotes `<redacted:<kind>>`, counts nothing (#407). The
/// writer says the count once its write has succeeded.
pub(super) fn render_counted(session: &Checkpoint) -> Result<(crate::markdown::Record, usize)> {
    validate_v2(session)?;
    let mut guarded = session.clone();
    let stored = guarded
        .source
        .as_ref()
        .map(|source| source.body().to_string())
        .unwrap_or_default();
    let kept: Vec<String> = guarded
        .source
        .as_ref()
        .map(|source| {
            source
                .fields()
                .into_iter()
                .map(|(_, value)| value)
                .collect()
        })
        .unwrap_or_default();
    let mut redacted = guard_leaks(&mut guarded, &stored, Kept::From(&kept))?;
    // REQ-records-006: under `--redact`, a leak already stored in the record's body, such
    // as a decision an older Chough wrote, is replaced where it stands, so the save adds no
    // redacted copy beside the original and the next plain save is not refused for it.
    if crate::leaks::redacting()
        && let Some(source) = guarded.source.as_mut()
    {
        redacted += source.redact_body(crate::leaks::Local::current());
    }
    let session = &guarded;
    let mut record = crate::session_md::render(session, crate::records::now()?)?;
    pr_as_written(&mut record, &session.meta.pr, session.source.as_ref())?;
    let content = record.render();
    ensure!(
        content.len() as u64 <= SESSION_LIMIT,
        "refused: the session record would be {} bytes, over its bound of {SESSION_LIMIT} bytes; run `chough session close {} --reason <text>` and then `chough session new <key>`; the session file is unchanged",
        content.len(),
        session.meta.id
    );
    Ok((record, redacted))
}

/// Each referenced observation that resolves to an open session's entry, as a link
/// relative to this session's folder with the entry's claim (REQ-records-004). An
/// observation held only as a receipt, or by no record, has no link.
pub(super) fn evidence_links(
    root: &Path,
    session: &Checkpoint,
) -> std::collections::BTreeMap<String, (String, String)> {
    let mut links = std::collections::BTreeMap::new();
    for id in &session.observations {
        // `<session id>/<evidence id>` of the entry that holds `id` by name or alias.
        let Ok(Some((qualified, entry))) = crate::evidence::resolve_entry(root, id) else {
            continue;
        };
        let Some((owner, name)) = qualified.split_once('/') else {
            continue;
        };
        let link = if owner == session.meta.id {
            format!("evidence/{name}.md")
        } else {
            format!("../{owner}/evidence/{name}.md")
        };
        links.insert(id.clone(), (link, entry.summary));
    }
    links
}

/// Save the checkpoint and its queued Timeline entries in one atomic replace; the
/// checkpoint then holds the record written and no queued entry.
pub(super) fn save_checkpoint(root: &Path, session: &mut Checkpoint) -> Result<()> {
    lock_checkpoint(root)?;
    remove_orphaned_session_temps(root)?;
    session.evidence_links = evidence_links(root, session);
    let (record, redacted) = render_counted(session)?;
    write_replace_bounded(
        root,
        &crate::sessions::checkpoint_path(root)?,
        &record.render(),
        SESSION_LIMIT,
    )?;
    // REQ-records-006: the count, once the write has succeeded.
    if crate::leaks::redacting() && redacted > 0 {
        eprintln!("chough: redacted {redacted} value(s) in the session record (--redact)");
    }
    // Under `--redact` the checkpoint then holds the values saved, so what a command
    // prints is what the session record says (REQ-records-006).
    if crate::leaks::redacting() {
        guard_leaks(session, "", Kept::All)?;
    }
    session.source = Some(record);
    session.pending.clear();
    Ok(())
}

#[derive(clap::Args)]
#[command(group(clap::ArgGroup::new("placement").args(["awaiting_human", "move_gate"]).multiple(true)))]
pub(super) struct CheckpointArgs {
    /// Replace the objective; this clears run consents tied to the old objective.
    #[arg(long)]
    objective: Option<String>,
    #[arg(long)]
    /// The next action `chough next` shows for the session, one line.
    next_action: Option<String>,
    /// The short human title of the journal post the move into done writes, one line of
    /// at most 72 bytes, such as "Chough 0.6.0: human-first records" (REQ-records-011);
    /// an empty value removes it.
    #[arg(long, allow_hyphen_values = true)]
    title: Option<String>,
    /// The journal post's summary, at most 900 bytes, one paragraph per line: what
    /// changed and why, what was verified with its final numbers, and what is next
    /// (REQ-records-011); an empty value removes it.
    #[arg(long, allow_hyphen_values = true)]
    summary: Option<String>,
    /// The session's pull request, a number or URL, one line; an empty value clears it
    /// (REQ-cli-007, #282).
    #[arg(long)]
    pr: Option<String>,
    /// The native change this session drives, such as a SpecSync change ID; checked
    /// against SpecSync before it is recorded.
    #[arg(long)]
    native_change: Option<String>,
    /// Record that this session's work needs no native change, with the reason, so its
    /// stage moves are not refused for lacking one. Human gates still hold.
    #[arg(long, value_name = "REASON", allow_hyphen_values = true)]
    no_native_change: Option<String>,
    /// A human decision the session recorded; repeat the flag for each one.
    #[arg(long = "decision")]
    decisions: Vec<String>,
    /// An open question the session is waiting on; repeat the flag for each one.
    #[arg(long = "question")]
    questions: Vec<String>,
    /// Resolve an open question by its exact text; its line stays, marked resolved.
    #[arg(long = "resolve-question")]
    resolved: Vec<String>,
    /// The answer to the one question `--resolve-question` names, appended to its line.
    #[arg(long, requires = "resolved")]
    answer: Option<String>,
    /// Work the session completed; repeat the flag for each item.
    #[arg(long = "completed")]
    completed: Vec<String>,
    /// Remove a completed entry by its exact text, before `--completed` adds any, so the
    /// two together correct a mistaken entry in one call.
    #[arg(long = "remove-completed")]
    remove_completed: Vec<String>,
    /// A blocker the session hit; repeat the flag for each one.
    #[arg(long = "blocker")]
    blockers: Vec<String>,
    /// Withdraw every blocker the session recorded.
    #[arg(long)]
    clear_blockers: bool,
    /// A real gate still waiting for a human decision.
    #[arg(long = "awaiting-human")]
    awaiting_human: Vec<String>,
    /// Withdraw every open gate; records no human decision.
    #[arg(long)]
    clear_awaiting_human: bool,
    /// Close one open gate by its exact text with the human's decision, recorded on
    /// their behalf; needs --decided-by, --words, --where and --recorded-by
    /// (REQ-cli-050). A relayed claim, not authenticated.
    #[arg(
        long,
        allow_hyphen_values = true,
        conflicts_with_all = ["clear_awaiting_human", "awaiting_human"]
    )]
    close_gate: Option<String>,
    /// Who is said to have decided the gate named by --close-gate.
    #[arg(long, allow_hyphen_values = true)]
    decided_by: Option<String>,
    /// Their words, verbatim.
    #[arg(long, allow_hyphen_values = true)]
    words: Option<String>,
    /// Where and when they said it, including who relayed it.
    #[arg(long = "where", allow_hyphen_values = true)]
    place: Option<String>,
    /// The agent recording the decision.
    #[arg(long, allow_hyphen_values = true)]
    recorded_by: Option<String>,
    /// The review verdict, `pass` or `block`, for a gate that drives review; required
    /// there and never read from the words (REQ-records-008).
    #[arg(long, value_parser = ["pass", "block"], requires = "close_gate", conflicts_with = "no_native")]
    verdict: Option<String>,
    /// Close a gate that drives a native step without running it: the human's decision
    /// is neither an approval nor a review, such as "change this first" at a scope gate.
    /// A request for changes at a review gate is a review: use `--verdict block`.
    #[arg(long, requires = "close_gate")]
    no_native: bool,
    /// Path to a signed capability chain (`corvid-cap/v1` or `corvid-cap/v2`)
    /// authenticating the human's decision offline against their configured `pubkey`
    /// (REQ-records-018, #571).
    #[arg(long, value_name = "PATH", requires = "close_gate")]
    attest_chain: Option<PathBuf>,
    /// Run every check a gate close runs, write nothing and run no native step, and
    /// report the projected record size; a rehearsal of the close that refuses like the
    /// close would (fix-438).
    #[arg(long, hide = true, requires = "close_gate")]
    dry_run: bool,
    /// The native step `chough change ship` already ran for this gate, which the
    /// decision names; nothing more runs (REQ-cli-059).
    #[arg(long, hide = true, requires = "close_gate", conflicts_with_all = ["verdict", "no_native"])]
    native_ran: Option<String>,
    /// The SpecSync command `chough change ship` ran for this gate, which the relay
    /// records as `native` with the actor it ran as (REQ-history-010).
    #[arg(long, hide = true, requires_all = ["native_ran", "native_actor"])]
    native_command: Option<String>,
    /// The SpecSync actor the shipped review ran as.
    #[arg(long, hide = true, requires = "native_command")]
    native_actor: Option<String>,
    /// The stage the gates added by --awaiting-human, or the gate --move-gate moves,
    /// hold (REQ-cli-030); by default the current stage, and required with --move-gate.
    #[arg(long, requires = "placement")]
    holds: Option<String>,
    /// The native step the gates added by --awaiting-human, or the gate --move-gate
    /// moves, drive when a human closes them: approve, review or none; by default
    /// approve for a gate held at plan, review for one held at accept and none otherwise.
    #[arg(long, value_parser = ["approve", "review", "none"], requires = "placement")]
    drives: Option<String>,
    /// Move one open gate, by its exact text, to the stage --holds names and the step
    /// --drives names, without closing it: it stays open and no decision is recorded
    /// (REQ-cli-030, #506).
    #[arg(
        long,
        allow_hyphen_values = true,
        requires = "holds",
        conflicts_with_all = ["clear_awaiting_human", "awaiting_human", "close_gate"]
    )]
    move_gate: Option<String>,
    /// The listed summary's digest the decision was given on (REQ-history-014), for
    /// `chough gate record` and `chough change ship --list`.
    #[arg(long, hide = true, requires_all = ["close_gate", "list"])]
    summary_digest: Option<String>,
    /// The gate list the summary came from (REQ-history-014).
    #[arg(long, hide = true, requires_all = ["close_gate", "summary_digest"])]
    list: Option<String>,
    /// An HI criterion the session covers, by ID; repeat the flag for each one.
    #[arg(long = "criterion")]
    criteria: Vec<String>,
    /// A requirement the session covers, by ID; repeat the flag for each one.
    #[arg(long = "requirement")]
    requirements: Vec<String>,
    /// A test case the session references, by ID; repeat the flag for each one.
    #[arg(long = "case")]
    cases: Vec<String>,
    /// A design document or note the session references; repeat the flag for each one.
    #[arg(long = "design")]
    design: Vec<String>,
    /// A file the session references; repeat the flag for each one.
    #[arg(long = "file")]
    files: Vec<String>,
    /// An evidence entry the session references, by ID; repeat the flag for each one.
    #[arg(long = "observation")]
    observations: Vec<String>,
    /// A bug the session references, by name or alias; repeat the flag for each one.
    #[arg(long = "bug")]
    bugs: Vec<String>,
}

fn push_unique(list: &mut Vec<String>, values: Vec<String>) {
    for value in values {
        if !list.contains(&value) {
            list.push(value);
        }
    }
}

/// Refuse to record a native change SpecSync does not report (issue 63). With SpecSync
/// configured, `specsync change status <id> --json` must succeed with a JSON response;
/// a missing change (SpecSync exits non-zero), a failed or timed-out read, or output
/// that is not JSON refuses before anything is written, and so does a reply that names
/// no change ID or whose `summary.id` or `change.id` names a different change. What the state means stays
/// with the stage gates. Without a configuration there is nothing to ask.
fn ensure_native_change_known(root: &Path, change: &str) -> Result<()> {
    if !stage::native_configured(root)? {
        return Ok(());
    }
    let response = native_json(root, "specsync", &["change", "status", change, "--json"]);
    if response.value.is_none() {
        let section = &response.section;
        bail!(
            "refused:native-change-unknown: SpecSync did not report native change {change}, so it was not recorded and the checkpoint is unchanged.\n{} ({}): {}\nRun `chough change status {change}` or create the change with `chough change new`.",
            section.source,
            section.state,
            section.content.trim_end()
        );
    }
    // The reply must be about the requested change: it must name a change ID
    // (`summary.id` or `change.id`; SpecSync 6.1 names both) and every ID it names
    // must match. A reply that names neither does not identify the change.
    let value = response.value.as_ref().expect("checked above");
    let named: Vec<&str> = [value.pointer("/summary/id"), value.pointer("/change/id")]
        .into_iter()
        .flatten()
        .map(|id| id.as_str().unwrap_or("a non-text change id"))
        .collect();
    if named.is_empty() {
        bail!(
            "refused:native-change-unknown: SpecSync's reply for native change {change} names no change ID, so it does not identify the change; it was not recorded and the checkpoint is unchanged.\nRun `chough change status {change}` and check that it reports the change.",
        );
    }
    if named.iter().any(|id| *id != change) {
        let reported = named.join(" and ");
        bail!(
            "refused:native-change-mismatch: SpecSync was asked for native change {change} but its reply names {reported}, so it was not recorded and the checkpoint is unchanged.\nRun `chough change status {change}` and record the ID it reports.",
        );
    }
    Ok(())
}

/// What every relayed decision says of itself (REQ-cli-050).
pub(super) const RELAY_PROVENANCE: &str = "a relayed claim, not authenticated: it records who is said to have decided, not proof that they did";

/// Why a relayed decision cannot be recorded. Each caller words the refusal with its
/// own command to run again (REQ-cli-050, REQ-cli-059).
pub(super) enum RelayProblem {
    /// Relay values were given without a gate: the flags given.
    WithoutGate(Vec<&'static str>),
    /// The gate, and the flags that are missing or blank.
    Incomplete(String, Vec<&'static str>),
    /// No open gate has this exact text: the text, and the closest open gate when one
    /// is close.
    NotOpen(String, Option<String>),
    /// The gate, and the length in bytes the decision would have.
    TooLong(String, usize),
    /// The `--decided-by` names no configured human, or two.
    Identity(anyhow::Error),
}

impl From<anyhow::Error> for RelayProblem {
    fn from(error: anyhow::Error) -> Self {
        RelayProblem::Identity(error)
    }
}

/// The open gate closest to `gate`, when one is close (F6): the fewest one-character
/// edits once case and runs of whitespace are folded, at most a quarter of the longer
/// text and at least one; the first open gate wins a tie.
fn closest_gate(open: &[String], gate: &str) -> Option<String> {
    let fold = |text: &str| -> Vec<char> {
        text.split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_lowercase()
            .chars()
            .collect()
    };
    let given = fold(gate);
    open.iter()
        .filter_map(|candidate| {
            let other = fold(candidate);
            let edits = edit_distance(&given, &other);
            (edits <= (given.len().max(other.len()) / 4).max(1)).then_some((edits, candidate))
        })
        .min_by_key(|(edits, _)| *edits)
        .map(|(_, candidate)| candidate.clone())
}

/// The fewest single-character insertions, deletions and substitutions that turn
/// `from` into `to`.
fn edit_distance(from: &[char], to: &[char]) -> usize {
    let mut previous: Vec<usize> = (0..=to.len()).collect();
    for (row, left) in from.iter().enumerate() {
        let mut current = vec![row + 1];
        for (column, right) in to.iter().enumerate() {
            let cost = previous[column] + usize::from(left != right);
            current.push(cost.min(previous[column + 1] + 1).min(current[column] + 1));
        }
        previous = current;
    }
    previous[to.len()]
}

/// A relayed decision: the gate it closes, the relay and the decision text.
pub(super) type Relayed = (String, stage::RelayedBy, String);

/// The gate, relay and decision a `--close-gate` relay records, checked against the
/// `open` gates before anything is read from SpecSync or written (REQ-cli-050).
/// `values` are the four flags with their values, in the order of
/// [`stage::RelayedBy::fields`].
pub(super) fn check_relay(
    root: &Path,
    open: &[String],
    gate: Option<&str>,
    values: [(&'static str, Option<&str>); 4],
) -> std::result::Result<Option<Relayed>, RelayProblem> {
    let Some(gate) = gate else {
        let given: Vec<&str> = values
            .iter()
            .filter(|(_, value)| value.is_some())
            .map(|(flag, _)| *flag)
            .collect();
        if !given.is_empty() {
            return Err(RelayProblem::WithoutGate(given));
        }
        return Ok(None);
    };
    let missing: Vec<&str> = values
        .iter()
        .filter(|(_, value)| value.is_none_or(|value| value.trim().is_empty()))
        .map(|(flag, _)| *flag)
        .collect();
    if !missing.is_empty() {
        return Err(RelayProblem::Incomplete(gate.into(), missing));
    }
    if !open.iter().any(|open| open == gate) {
        return Err(RelayProblem::NotOpen(gate.into(), closest_gate(open, gate)));
    }
    let text = |index: usize| values[index].1.unwrap_or_default().to_string();
    let relay = stage::RelayedBy {
        decided_by: text(0),
        words: text(1),
        place: text(2),
        recorded_by: text(3),
        summary_digest: None,
        list: None,
        native: None,
        actor: None,
    };
    // REQ-records-008: the decision names the display name the relay's decided-by
    // resolved to, while the relay keeps the typed value as its audit trail.
    let human = crate::humans::resolve(root, &relay.decided_by).map_err(RelayProblem::from)?;
    let decision = decision_text(gate, &relay, None, &human.name, None);
    if decision.len() > stage::RELAY_TEXT_LIMIT {
        return Err(RelayProblem::TooLong(gate.into(), decision.len()));
    }
    Ok(Some((gate.into(), relay, decision)))
}

/// Verify an optional `--attest-chain` against `human.pubkey` and enforce
/// `human.require_signed` before any native step runs or any file is written
/// (REQ-records-018, #571).
pub(super) fn verify_gate_attestation(
    root: &Path,
    human: &crate::humans::Human,
    attest_chain: Option<&Path>,
) -> Result<Option<crate::attest::VerifiedGateChain>> {
    match attest_chain {
        Some(chain_path) => {
            let Some(pubkey) = human.pubkey.as_deref().filter(|k| !k.trim().is_empty()) else {
                bail!(
                    "refused:missing-pubkey: {} has no pubkey configured in the identity file, so --attest-chain cannot be verified and nothing was written.\nAdd `pubkey = \"<58-char Algorand address>\"` to their [[human]] in {} or $XDG_CONFIG_HOME/chough/identity.toml, then run the step again.",
                    human.name,
                    crate::humans::LOCAL_FILE
                );
            };
            let verified = crate::attest::verify_gate_chain(root, chain_path, pubkey, "classical")
                .map_err(|error| {
                    anyhow::anyhow!(
                        "refused:invalid-attestation: capability chain failed verification against {}'s configured pubkey ({error}); nothing ran or was written.",
                        human.name
                    )
                })?;
            Ok(Some(verified))
        }
        None => {
            if human.require_signed {
                bail!(
                    "refused:signature-required: {} requires cryptographically authenticated gate decisions (`require_signed = true`), so an unsigned relayed close is refused and nothing ran or was written.\nPass `--attest-chain <path>` with a valid capability chain signed by their configured key.",
                    human.name
                );
            }
            Ok(None)
        }
    }
}

/// The decision a relayed gate close adds: who decided, their words, where, the
/// recording agent and, when one ran, the native step (REQ-cli-050, REQ-records-008).
pub(super) fn decision_text(
    gate: &str,
    relay: &stage::RelayedBy,
    step: Option<&str>,
    display_name: &str,
    attestation: Option<&crate::attest::VerifiedGateChain>,
) -> String {
    let provenance = match attestation {
        Some(verified) => verified.provenance_phrase(),
        None => "a relayed claim, not authenticated".to_string(),
    };
    let mut text = format!(
        "{} decided \"{gate}\": \"{}\" ({}); recorded by {}; {provenance}",
        display_name, relay.words, relay.place, relay.recorded_by
    );
    if let Some(step) = step {
        text.push_str("; ");
        text.push_str(step);
    }
    text
}

/// The sentence a gate-driven native approval's decision names the step by
/// (REQ-cli-090, #544): the passthrough the gate close drove (REQ-cli-071), with the
/// provenance marker adjacent. It never reads as an agent running an approve
/// command as the human — the form REQ-cli-090 forbids after #544; the mechanism is
/// untouched.
fn passthrough_approval(
    actor: &str,
    recorder: &str,
    attestation: Option<&crate::attest::VerifiedGateChain>,
) -> String {
    match attestation {
        Some(verified) => format!(
            "native approval driven by the gate close as {actor} (human words quoted above, recorded by {recorder}; {})",
            verified.provenance_phrase()
        ),
        None => format!(
            "native approval driven by the gate close as {actor} (relayed: human words quoted above, recorded by {recorder}; a relayed claim, not authenticated)"
        ),
    }
}

/// Check the four relay values for leaks, or redact them under `--redact`, before
/// anything runs (REQ-cli-050, REQ-records-006); returns how many were redacted.
pub(super) fn guard_relay(relay: &mut stage::RelayedBy) -> Result<usize> {
    use crate::leaks::{Local, guard};
    let local = Local::current();
    Ok(guard(local, "--decided-by", &mut relay.decided_by)?
        + guard(local, "--words", &mut relay.words)?
        + guard(local, "--where", &mut relay.place)?
        + guard(local, "--recorded-by", &mut relay.recorded_by)?)
}

/// The native step a relayed gate close runs as the decided human (REQ-records-008).
pub(super) struct NativeStep {
    pub(super) change: String,
    pub(super) human: crate::humans::Human,
    pub(super) step: crate::humans::Step,
}

/// Whether a native change can apply to this session: SpecSync is configured and the
/// session does not record that it needs none (`no_native_change`). Without one, a gate
/// drives nothing by default and closes as one that drives nothing (REQ-cli-030, #388).
pub(super) fn native_applies(root: &Path, session: &Checkpoint) -> Result<bool> {
    Ok(session.no_native_change.is_none() && stage::native_configured(root)?)
}

/// The step `gate` drives when it closes: the recorded step, or none when no native
/// change can apply to the session (#388), so a close, its decision and the next action
/// it leaves all read the same step.
pub(super) fn effective_drives(
    root: &Path,
    session: &Checkpoint,
    gate: &str,
) -> Result<crate::humans::Drives> {
    if !native_applies(root, session)? {
        return Ok(crate::humans::Drives::None);
    }
    Ok(crate::session_md::gate(session, gate).drives())
}

/// Why the close of a gate that drives no native step ran none: its report's
/// `native_step` says so, while its decision names no step (REQ-records-008).
const DRIVES_NONE: &str = "no native step ran (the gate drives none)";

/// What closing `gate` with `relay` runs, checked before anything runs: the step the
/// gate drives as the configured human, or nothing for a gate that drives nothing or a
/// close with `--no-native`. Returns the step and the text the decision names it by;
/// only a gate that drives nothing has no text, and its report gives [`DRIVES_NONE`].
pub(super) fn native_step_for(
    root: &Path,
    session: &Checkpoint,
    gate: &str,
    relay: &stage::RelayedBy,
    verdict: Option<&str>,
    no_native: bool,
    attestation: Option<&crate::attest::VerifiedGateChain>,
) -> Result<(
    Option<NativeStep>,
    Option<String>,
    Option<crate::humans::Human>,
)> {
    use crate::humans::{Drives, Step};
    // #388: a gate recorded as driving a native step closes as one that drives nothing
    // when no native change can apply, such as one opened at plan before the session
    // recorded `--no-native-change`.
    let drives = effective_drives(root, session, gate)?;
    match (drives, verdict) {
        (Drives::Review, None) if !no_native => bail!(
            "refused:verdict-required: gate \"{gate}\" drives the native review, which needs the human's verdict as --verdict pass or --verdict block (never read from their words), so nothing ran or was saved.\nRun the same command with --verdict, or with --no-native for a decision that is neither an approval nor a review."
        ),
        (Drives::Approve | Drives::None, Some(_)) => bail!(
            "refused:verdict-not-applicable: gate \"{gate}\" drives {}, not a review, so --verdict does not apply; nothing ran or was saved.\nRun the same command without --verdict.",
            if drives == Drives::None {
                "no native step"
            } else {
                "the native approval"
            }
        ),
        _ => {}
    }
    // REQ-records-008: every close names one configured human, whatever the gate drives
    // and with or without --no-native, before anything runs or is written.
    let human = crate::humans::resolve(root, &relay.decided_by)?;
    if drives == Drives::None {
        return Ok((None, None, Some(human)));
    }
    if no_native {
        return Ok((
            None,
            Some(format!(
                "no native {} ran (--no-native)",
                if drives == Drives::Approve {
                    "approval"
                } else {
                    "review"
                }
            )),
            Some(human),
        ));
    }
    let Some(change) = session.native_change.clone() else {
        bail!(
            "refused:no-native-change: gate \"{gate}\" drives the native {}, and the session records no native change, so nothing ran or was saved.\nRun `chough checkpoint --native-change <id>` first, or close the gate with --no-native for a decision that is neither an approval nor a review.",
            drives.name()
        );
    };
    // REQ-records-008 (#388): a native step runs as the person's SpecSync actor, so a
    // person with none is refused here, before anything runs.
    human.native_actor()?;
    let step = match drives {
        Drives::Approve => {
            // #487: when the change's approval ledger already records a definition
            // approval for this same decision — the same words and citation, whether the
            // relay came through `chough change approve` or an earlier gate close — the
            // close records the closure and links the existing approval instead of
            // approving again and appending a second record.
            if stage::decision_already_approved(root, &change, &human, &relay.words, &relay.place) {
                return Ok((
                    None,
                    Some(format!(
                        "native approve did not run: the definition was already approved for this decision; `chough change status {change}` links the record"
                    )),
                    Some(human),
                ));
            }
            Step::Approve {
                note: crate::humans::approval_note(
                    &human,
                    gate,
                    relay,
                    &crate::session_md::iso_time(crate::records::now()?),
                    attestation,
                ),
                relay: relay.into(),
            }
        }
        _ => Step::Review {
            verdict: verdict.unwrap_or("pass").to_string(),
            relay: relay.into(),
        },
    };
    // REQ-cli-090 (#544): the approval's sentence describes the passthrough the gate
    // close drove, never an agent running an approve command as the human; the review's
    // sentence keeps the step summary.
    let summary = match &step {
        Step::Approve { .. } => {
            passthrough_approval(&human.specsync_actor, &relay.recorded_by, attestation)
        }
        Step::Review { .. } => step.summary(&change, &human),
    };
    Ok((
        Some(NativeStep {
            change,
            human: human.clone(),
            step,
        }),
        Some(summary),
        Some(human),
    ))
}

/// Run a checked native step; on a SpecSync refusal pass its output and exit code
/// through and end the process, so nothing is recorded (REQ-records-008).
pub(super) fn run_native_step(
    root: &Path,
    native: &NativeStep,
    attestation: Option<&crate::attest::VerifiedGateChain>,
) -> Result<serde_json::Value> {
    use std::io::Write;
    let ran = crate::humans::run(root, &native.change, &native.human, &native.step)?;
    if ran.code != 0 {
        let _ = std::io::stdout().write_all(&ran.stdout);
        let _ = std::io::stdout().flush();
        let _ = std::io::stderr().write_all(&ran.stderr);
        let _ = std::io::stderr().flush();
        std::process::exit(ran.code);
    }
    // SpecSync's own report goes to standard error, so standard output stays one JSON
    // document.
    let _ = std::io::stderr().write_all(&ran.stdout);
    let _ = std::io::stderr().write_all(&ran.stderr);
    Ok(json!({
        // REQ-cli-090 (#544): the report carries the same passthrough sentence the
        // decision writes.
        "ran": match &native.step {
            crate::humans::Step::Approve { relay, .. } => passthrough_approval(
                &native.human.specsync_actor,
                &relay.recorded_by,
                attestation,
            ),
            other => other.summary(&native.change, &native.human),
        },
        "human": native.human.name,
        "specsync_actor": native.human.specsync_actor,
        "exit_code": ran.code,
    }))
}

/// The actor and time of the Timeline's newest `gate-closed` entry whose text is
/// exactly `gate`, as `already closed by <actor> at <time>` names them (REQ-cli-088,
/// fix-543). The actor is the relayed decision's decided-by when the close relayed one
/// — the person who made the decision — else the entry's acting agent, else an unknown
/// agent; a close never names an actor the record does not carry. The record is only
/// read: the idempotent close rewrites nothing and appends no event.
fn closed_gate_record(session: &Checkpoint, gate: &str) -> Option<(String, String)> {
    let entries = crate::session_md::timeline(session.source.as_ref()?).ok()?;
    entries
        .iter()
        .rev()
        .find(|entry| {
            entry.transition.kind == crate::stage::GATE_CLOSED
                && (entry.transition.gate.as_deref() == Some(gate)
                    || entry.transition.reason.as_deref() == Some(gate))
        })
        .map(|entry| {
            let actor = entry
                .transition
                .relayed_by
                .as_ref()
                .and_then(|relay| {
                    (!relay.decided_by.trim().is_empty()).then(|| relay.decided_by.clone())
                })
                .or_else(|| entry.transition.actor.as_ref().map(|actor| actor.display()))
                .unwrap_or_else(|| "unknown agent".to_string());
            (
                actor,
                crate::session_md::iso_time(entry.transition.at_unix_seconds),
            )
        })
}

/// The gate, relay and decision `--close-gate` records, checked before anything is
/// read from SpecSync or written (REQ-cli-050). Every refusal saves nothing.
fn relayed_decision(
    root: &Path,
    session: &Checkpoint,
    args: &CheckpointArgs,
) -> Result<Option<Relayed>> {
    let values = [
        ("--decided-by", args.decided_by.as_deref()),
        ("--words", args.words.as_deref()),
        ("--where", args.place.as_deref()),
        ("--recorded-by", args.recorded_by.as_deref()),
    ];
    check_relay(root, &session.awaiting_human, args.close_gate.as_deref(), values)
        .map_err(|problem| {
        match problem {
            RelayProblem::WithoutGate(given) => anyhow::anyhow!(
                "refused:relay-without-gate: {} describe a human's decision at a gate, so they need --close-gate with that gate's exact text; nothing was saved.\nRun `chough next` to list the open gates, then `{}` with one of them.",
                given.join(", "),
                stage::CLOSE_GATE_COMMAND
            ),
            // REQ-records-006 (#367): the gate a person typed is shown only when clean.
            RelayProblem::Incomplete(gate, missing) => anyhow::anyhow!(
                "refused:relay-incomplete: closing gate \"{}\" on a human's behalf needs who decided, their words, where they said them and the recording agent; {} {} missing or blank, so nothing was saved.\nRun `chough checkpoint --close-gate \"{}\" --decided-by \"<who>\" --words \"<their words>\" --where \"<where>\" --recorded-by \"<agent>\"`.",
                crate::leaks::shown("gate", &gate),
                missing.join(", "),
                if missing.len() == 1 { "is" } else { "are" },
                gate_to_type(&gate)
            ),
            RelayProblem::NotOpen(gate, closest) => anyhow::anyhow!(
                "refused:gate-not-open: no open gate has the exact text \"{}\", so nothing was saved.{}\nRun `chough next` to list the open gates, then close one by its exact text.",
                crate::leaks::shown("gate", &gate),
                closest
                    .map(|closest| format!(" Did you mean \"{closest}\"?"))
                    .unwrap_or_default()
            ),
            RelayProblem::TooLong(gate, length) => anyhow::anyhow!(
                "refused:relay-too-long: the decision for gate \"{}\" would be {length} bytes, over the {}-byte checkpoint text bound, so nothing was saved.\nShorten --words or --where (keep the full text in a committed file and name it in --where), then run `chough checkpoint --close-gate \"{}\"` with the four values again.",
                crate::leaks::shown("gate", &gate),
                stage::RELAY_TEXT_LIMIT,
                gate_to_type(&gate)
            ),
            RelayProblem::Identity(error) => error,
        }
    })
}

/// The gate text a recovery command tells the person to type: the gate when it is clean,
/// otherwise a `<gate>` placeholder, so the hint never repeats a value an error would not
/// show (REQ-records-006, #367).
fn gate_to_type(gate: &str) -> String {
    match crate::leaks::unshowable(gate) {
        None => gate.to_string(),
        Some(_) => "<gate>".to_string(),
    }
}

/// Refuse, before anything is written, gates added with `--drives approve` or `--drives
/// review` and no `--holds` while the current stage is not the one that step belongs to,
/// so a gate meant for a later decision is not held at the stage the session lags at
/// (REQ-cli-030, #506).
fn refuse_unstated_holds(session: &Checkpoint, args: &CheckpointArgs) -> Result<()> {
    if args.awaiting_human.is_empty() || args.holds.is_some() {
        return Ok(());
    }
    let Some(drives) = args.drives.as_deref() else {
        return Ok(());
    };
    let stage_of = match drives {
        "approve" => "plan",
        "review" => "accept",
        _ => return Ok(()),
    };
    let current = &session.stage.current;
    if current == stage_of {
        return Ok(());
    }
    bail!(
        "refused:gate-holds-unstated: --drives {drives} belongs to a gate held at {stage_of}, but the session is at {current} and --holds was not given, so nothing was saved.\nAdd `--holds {stage_of}` for a decision made at {stage_of}, or `--holds {current}` to keep the gate at {current}; if the session has fallen behind its native change, `chough next` names the stage to advance to."
    )
}

/// Re-home one open gate to the stage `--holds` names and the step `--drives` names, by
/// default that stage's step, keeping it open and recording no decision (REQ-cli-030,
/// #506). Returns the gate, for its `gate-moved` Timeline entry.
fn move_gate(
    root: &Path,
    session: &mut Checkpoint,
    gate: &str,
    args: &CheckpointArgs,
) -> Result<String> {
    if !session.awaiting_human.iter().any(|open| open == gate) {
        bail!(
            "refused:gate-not-open: no open gate has that exact text: {}; `chough gate list` names the open gates, so nothing was saved",
            crate::leaks::shown("--move-gate", gate)
        );
    }
    let holds = args
        .holds
        .clone()
        .context("--move-gate needs --holds naming the stage the gate moves to")?;
    let native = native_applies(root, session)?;
    let drives = args.drives.clone().unwrap_or_else(|| {
        crate::humans::Drives::default_with(&holds, native)
            .name()
            .to_string()
    });
    let before = crate::session_md::gate(session, gate);
    if before.holds == holds && before.drives == drives {
        bail!(
            "refused:gate-not-moved: the gate already holds {holds} and drives {drives}, so nothing was saved"
        );
    }
    match session.meta.gates.iter_mut().find(|meta| meta.gate == gate) {
        Some(meta) => {
            meta.holds = holds;
            meta.drives = drives;
        }
        None => session.meta.gates.push(crate::session_md::GateMeta {
            gate: gate.to_string(),
            holds,
            drives,
            opened: String::new(),
        }),
    }
    Ok(gate.to_string())
}

/// Queue a gate-closed entry for each of `cleared` and a gate-opened entry for each of
/// `opened` for the next save.
fn queue_gate_events(
    root: &Path,
    session: &mut Checkpoint,
    current_stage: &str,
    cleared: &[String],
    opened: &[String],
    relay_for: impl Fn(&String) -> Option<stage::RelayedBy>,
) -> Result<()> {
    for gate in cleared {
        stage::log_gate(
            root,
            session,
            stage::GATE_CLOSED,
            current_stage,
            gate,
            relay_for(gate),
        )?;
    }
    for gate in opened {
        stage::log_gate(root, session, stage::GATE_OPENED, current_stage, gate, None)?;
    }
    Ok(())
}

/// Withdraw every open awaiting-human gate of the canonical checkpoint, as
/// `chough checkpoint --clear-awaiting-human` does: gate-closed events with no relayed
/// decision, and no decision recorded. Each gate-closed entry carries `reason`, the
/// words `chough doctor --fix --reason` was given (REQ-history-012, #250). Returns the
/// withdrawn gates.
pub(super) fn withdraw_gates(root: &Path, reason: &str) -> Result<Vec<String>> {
    // REQ-records-006: the reason is a written value, so it is refused for a leak, or
    // redacted under `--redact`, before anything is written, as `session close
    // --reason` is.
    let mut reason = reason.to_string();
    crate::leaks::guard(crate::leaks::Local::current(), "reason", &mut reason)?;
    let mut session = read_checkpoint(root)?;
    let cleared = std::mem::take(&mut session.awaiting_human);
    if cleared.is_empty() {
        return Ok(cleared);
    }
    let current_stage = session.stage.current.clone();
    let queued = session.pending.len();
    queue_gate_events(root, &mut session, &current_stage, &cleared, &[], |_| None)?;
    for entry in session.pending.iter_mut().skip(queued) {
        if entry.kind == stage::GATE_CLOSED {
            entry.withdrawn = Some(reason.clone());
        }
    }
    save_checkpoint(root, &mut session)?;
    Ok(cleared)
}

/// What a gate close decided, which the next action it leaves names with the step that
/// decision allows (F3, REQ-cli-021).
#[derive(Clone, Copy)]
pub(super) enum Closed {
    /// The native approval ran: the stage can move on.
    Approved,
    /// The gate drives no native step: the close is the decision, and the stage can move
    /// on. It decided nothing more, so "closed" is said once (F12a).
    Nothing,
    /// The native review recorded pass: the change ships next.
    ReviewPass,
    /// The native review recorded block: the work goes back to build.
    ReviewBlock,
    /// `chough change ship` shipped before this close, with the review it ran or found
    /// current (`reviewed`), or none for a gate that drives approval: the move into done.
    Shipped { reviewed: bool },
    /// `--no-native`: a decision that is neither an approval nor a review, so the agent
    /// records the next action it calls for.
    NoNative,
}

pub(super) fn close_decision(
    drives: crate::humans::Drives,
    verdict: Option<&str>,
    no_native: bool,
    native_ran: bool,
) -> Closed {
    use crate::humans::Drives;
    match drives {
        Drives::None => Closed::Nothing,
        _ if no_native => Closed::NoNative,
        _ if native_ran => Closed::Shipped {
            reviewed: drives == Drives::Review,
        },
        Drives::Approve => Closed::Approved,
        Drives::Review if verdict == Some("block") => Closed::ReviewBlock,
        Drives::Review => Closed::ReviewPass,
    }
}

/// The start and the decision mark of the next action a gate close leaves.
const CLOSED_GATE_HEAD: &str = "Gate \"";
const CLOSED_GATE_MARK: &str = "\" closed";

/// Whether `next_action` is one a gate close left (REQ-cli-021, t38n F1), which the move
/// it names replaces.
pub(super) fn is_gate_close_next_action(next_action: &str) -> bool {
    next_action.starts_with(CLOSED_GATE_HEAD) && next_action.contains(CLOSED_GATE_MARK)
}

/// The next action a close of the last gate holding the current stage leaves: the gate,
/// on one line and cut so the next action stays within 4096 bytes, the decision when it
/// made one beyond closing, and the step it allows, never `chough next` (F3). `change`
/// is the session's native change, which a review pass ships.
pub(super) fn closed_gate_next_action(gate: &str, closed: Closed, change: Option<&str>) -> String {
    let advance = "run `chough stage advance` to move on".to_string();
    let (decided, step) = match closed {
        Closed::Approved => (" (approved)", advance),
        Closed::Nothing => ("", advance),
        Closed::ReviewPass => (
            " (review pass)",
            format!(
                "run `chough change ship {}` to ship",
                change.unwrap_or("<id>")
            ),
        ),
        Closed::ReviewBlock => (
            " (review block)",
            "run `chough stage back --to build --reason \"<why>\"` to address the review".into(),
        ),
        Closed::Shipped { reviewed } => (
            if reviewed { " (review pass)" } else { "" },
            "the change shipped, so run `chough stage advance --to done`".into(),
        ),
        Closed::NoNative => (
            "",
            "record the next action the decision calls for with `chough checkpoint --next-action \"<action>\"`".into(),
        ),
    };
    let head = CLOSED_GATE_HEAD;
    let tail = format!("{CLOSED_GATE_MARK}{decided}; {step}.");
    let room = 4_096 - head.len() - tail.len();
    let mut name = String::new();
    for character in gate
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
    {
        if name.len() + character.len_utf8() > room {
            break;
        }
        name.push(character);
    }
    format!("{head}{name}{tail}")
}

/// The next action a close of one open gate leaves on the session, as the close runs it
/// (F3, REQ-cli-021): unless the call gives its own, it names the gate the decision closed,
/// on one line and cut so the next action stays within its bound, and the step it allows,
/// never `chough next`; the decision closed the gate, so the move it names is replaced.
#[allow(clippy::too_many_arguments)]
pub(super) fn apply_gate_close_next_action(
    root: &Path,
    session: &mut Checkpoint,
    gate: &str,
    holds: &str,
    next_given: bool,
    verdict: Option<&str>,
    no_native: bool,
    native_ran: bool,
) -> bool {
    let decision = close_decision(
        effective_drives(root, session, gate)
            .unwrap_or_else(|_| crate::session_md::gate(session, gate).drives()),
        verdict,
        no_native,
        native_ran,
    );
    if !next_given
        && *holds == session.stage.current
        && !session
            .awaiting_human
            .iter()
            .any(|open| crate::session_md::gate(session, open).holds == session.stage.current)
    {
        session.next_action =
            closed_gate_next_action(gate, decision, session.native_change.as_deref());
    }
    false
}

impl CheckpointArgs {
    /// Whether this call only shows the checkpoint and changes nothing (REQ-cli-069), so
    /// it still runs while `.chough/` is mid-conflict. The destructuring names every
    /// field, so a new one cannot be left out of this test unnoticed.
    pub(super) fn only_shows(&self) -> bool {
        let Self {
            objective,
            next_action,
            title,
            summary,
            pr,
            native_change,
            no_native_change,
            decisions,
            questions,
            resolved,
            answer,
            completed,
            remove_completed,
            blockers,
            clear_blockers,
            awaiting_human,
            clear_awaiting_human,
            close_gate,
            decided_by,
            words,
            place,
            recorded_by,
            verdict,
            no_native,
            attest_chain,
            dry_run,
            native_ran,
            native_command,
            native_actor,
            holds,
            drives,
            move_gate,
            summary_digest,
            list,
            criteria,
            requirements,
            cases,
            design,
            files,
            observations,
            bugs,
        } = self;
        objective.is_none()
            && next_action.is_none()
            && title.is_none()
            && summary.is_none()
            && pr.is_none()
            && native_change.is_none()
            && no_native_change.is_none()
            && answer.is_none()
            && close_gate.is_none()
            && decided_by.is_none()
            && words.is_none()
            && place.is_none()
            && recorded_by.is_none()
            && verdict.is_none()
            && attest_chain.is_none()
            && native_ran.is_none()
            && native_command.is_none()
            && native_actor.is_none()
            && holds.is_none()
            && drives.is_none()
            && move_gate.is_none()
            && summary_digest.is_none()
            && list.is_none()
            && !clear_blockers
            && !clear_awaiting_human
            && !no_native
            && !dry_run
            && [
                decisions,
                questions,
                resolved,
                completed,
                remove_completed,
                blockers,
                awaiting_human,
                criteria,
                requirements,
                cases,
                design,
                files,
                observations,
                bugs,
            ]
            .iter()
            .all(|list| list.is_empty())
    }
}

pub(super) fn checkpoint_command(root: &Path, args: CheckpointArgs) -> Result<()> {
    let mut session = read_checkpoint(root)?;
    // REQ-cli-088 (fix-543): a repeated --close-gate whose exact text matches a gate
    // the Timeline already shows closed exits 0 with the original actor and time,
    // saving nothing and writing no transition, so an orchestrator loop can retry
    // batch gate-closes without mistaking a silent skip for a success. A gate still
    // open, a text no gate holds, or a close missing one of the four relay values
    // keeps the behavior below unchanged.
    if let Some(gate) = args.close_gate.as_deref()
        && [
            args.decided_by.as_deref(),
            args.words.as_deref(),
            args.place.as_deref(),
            args.recorded_by.as_deref(),
        ]
        .iter()
        .all(|value| value.is_some_and(|value| !value.trim().is_empty()))
        && !session.awaiting_human.iter().any(|open| open == gate)
        && let Some((actor, at)) = closed_gate_record(&session, gate)
    {
        println!("already closed by {actor} at {at}");
        return Ok(());
    }
    // REQ-cli-032: references the list would gain past its bound are refused before
    // anything runs or is written; one it already holds adds nothing.
    let gained: std::collections::BTreeSet<&String> = args
        .observations
        .iter()
        .filter(|id| !session.observations.contains(id))
        .collect();
    if session.observations.len() + gained.len() > MAX_OBSERVATIONS {
        bail!(observations_full(
            root,
            session.observations.len(),
            gained.len()
        )?);
    }
    let mut relayed = relayed_decision(root, &session, &args)?;
    if let Some((_, relay, _)) = relayed.as_mut() {
        relay.summary_digest = args.summary_digest.clone();
        relay.list = args.list.clone();
        let probe = stage::Transition {
            schema_version: 1,
            at_unix_seconds: 0,
            kind: stage::GATE_CLOSED.into(),
            from: "intent".into(),
            to: "intent".into(),
            reason: None,
            gate: None,
            revision: None,
            refresh: vec![],
            backfill: None,
            relayed_by: Some(relay.clone()),
            direct_write: None,
            actor: None,
            holds: None,
            drives: None,
            corrects: None,
            withdrawn: None,
        };
        stage::validate_relay(&probe)
            .context("the summary digest and list are not a valid pair; nothing was saved")?;
    }
    // REQ-records-008: the relay passes the leak guard, and the native step the gate
    // drives is resolved, before anything runs.
    let mut native = None;
    let mut native_text = None;
    let mut native_report: Option<serde_json::Value> = None;
    let mut attested: Option<crate::attest::VerifiedGateChain> = None;
    let mut attested_human_name: Option<String> = None;
    if let Some((gate, relay, decision)) = relayed.as_mut() {
        guard_relay(relay)?;
        let human = crate::humans::resolve(root, &relay.decided_by)?;
        attested = verify_gate_attestation(root, &human, args.attest_chain.as_deref())?;
        attested_human_name = Some(human.name.clone());
        let (next_native, next_native_text, next_native_human) = match &args.native_ran {
            Some(ran) => {
                // REQ-history-010: the review `chough change ship` ran for this gate is
                // named on the relay as a close that runs it would name it.
                if let (Some(command), Some(actor)) = (&args.native_command, &args.native_actor) {
                    relay.native = Some(command.clone());
                    relay.actor = Some(actor.clone());
                    // The report names the step that ran, as a close that runs it does.
                    native_report = Some(json!({
                        "ran": ran,
                        "specsync_actor": actor,
                        "ran_by": "chough change ship",
                    }));
                }
                (None, Some(ran.clone()), Some(human))
            }
            None => native_step_for(
                root,
                &session,
                gate,
                relay,
                args.verdict.as_deref(),
                args.no_native,
                attested.as_ref(),
            )?,
        };
        native = next_native;
        native_text = next_native_text;
        // REQ-history-010: the entry names the SpecSync command the close runs and the
        // actor it runs as.
        if let Some(step) = &native {
            let verb = match step.step {
                crate::humans::Step::Approve { .. } => "approve",
                crate::humans::Step::Review { .. } => "review",
            };
            relay.native = Some(format!("specsync change {verb} {}", step.change));
            relay.actor = Some(step.human.specsync_actor.clone());
        }
        // REQ-records-008: the close names one configured human, so the decision it
        // renders names the display name the relay's decided-by resolved to.
        let display_name = next_native_human
            .as_ref()
            .map(|human| human.name.as_str())
            .unwrap_or(&relay.decided_by);
        *decision = decision_text(
            gate,
            relay,
            native_text.as_deref(),
            display_name,
            attested.as_ref(),
        );
        if decision.len() > stage::RELAY_TEXT_LIMIT {
            bail!(
                "refused:relay-too-long: the decision for gate \"{gate}\" would be {} bytes, over the {}-byte checkpoint text bound, so nothing ran or was saved.\nShorten --words or --where (keep the full text in a committed file and name it in --where), then run `chough checkpoint --close-gate \"{gate}\"` with the four values again.",
                decision.len(),
                stage::RELAY_TEXT_LIMIT
            );
        }
    }
    // Fresh-eyes finding 12: what a close decided and the stage its gate holds, read
    // before the gate leaves the session, and whether this call gives its own next action.
    let closing = relayed.as_ref().map(|(gate, _, _)| {
        let meta = crate::session_md::gate(&session, gate);
        let decision = close_decision(
            effective_drives(root, &session, gate).unwrap_or_else(|_| meta.drives()),
            args.verdict.as_deref(),
            args.no_native,
            args.native_ran.is_some(),
        );
        (gate.clone(), meta.holds, decision)
    });
    let next_given = args.next_action.is_some();
    if let Some(holds) = &args.holds {
        ensure!(
            stage::is_stage(holds),
            "--holds must name a stage (a main stage, release or a side stage); got {}, so nothing was saved",
            crate::leaks::shown("--holds", holds)
        );
    }
    refuse_unstated_holds(&session, &args)?;
    let moved = match &args.move_gate {
        Some(gate) => Some(move_gate(root, &mut session, gate, &args)?),
        None => None,
    };
    let mut changed = moved.is_some();
    if let Some(objective) = args.objective {
        ensure_text("objective", &objective)?;
        if objective != session.objective {
            session.objective = objective;
            session.run_consents.clear();
        }
        changed = true;
    }
    if let Some(next_action) = args.next_action {
        ensure_text("next action", &next_action)?;
        session.next_action = next_action;
        changed = true;
    }
    if let Some(title) = args.title {
        // REQ-records-016: a control character, a line break among them, is refused
        // before the title's own one-line check.
        crate::leaks::check_controls("title", &title, false)?;
        session.meta.title = crate::journal::checked_title(&title)?;
        changed = true;
    }
    if let Some(summary) = args.summary {
        session.meta.summary = crate::journal::checked_summary(&summary)?;
        changed = true;
    }
    // REQ-cli-007 (#282, #353): an empty value clears the pull request; any other is a
    // control character refused first (REQ-records-016), then a pull request number or
    // an http(s) URL, or refused naming the two forms and never the value; the save's
    // leak guard checks it as it always has. Like --objective and --title, it adds no
    // Timeline entry.
    if let Some(pr) = args.pr {
        session.meta.pr = if pr.is_empty() {
            // Cleared, `pr` leaves the front matter and stays out of it at every later
            // save; a session that never set one keeps the `pr: ""` it was written with.
            if let Some(source) = session.source.as_mut() {
                source.remove("pr");
            }
            String::new()
        } else {
            crate::leaks::check_controls("pr", &pr, false)?;
            ensure_text("pr", &pr)?;
            pull_request(&pr).ok_or_else(|| {
                anyhow::anyhow!(
                    "refused: --pr takes a pull request number, such as 42 or #42, or an http:// or https:// URL to it; nothing was saved"
                )
            })?
        };
        changed = true;
    }
    if let Some(change) = args.native_change {
        ensure!(
            valid_change_id(&change),
            "invalid native change ID: up to {CHANGE_ID_LIMIT} bytes of letters, digits, - and _"
        );
        ensure_native_change_known(root, &change)?;
        session.native_change = Some(change);
        // A session with a native change no longer says it needs none (#281).
        session.no_native_change = None;
        changed = true;
    }
    if let Some(reason) = args.no_native_change {
        let reason = reason.trim().to_string();
        ensure!(
            !reason.is_empty(),
            "--no-native-change needs a reason: say why this session's work needs no native change"
        );
        ensure!(
            !(reason.starts_with('<') && reason.ends_with('>')),
            "--no-native-change got the placeholder {}: replace it with the reason this session's work needs no native change",
            crate::leaks::shown("--no-native-change", &reason)
        );
        ensure_text("no_native_change", &reason)?;
        if let Some(change) = &session.native_change {
            bail!(
                "refused: the session records native change {change}, so it cannot also record that it needs none; nothing was saved."
            );
        }
        session.no_native_change = Some(reason);
        changed = true;
    }
    // Clears run before additions, so entries given in the same call are kept.
    if args.clear_blockers {
        session.blockers.clear();
        changed = true;
    }
    let cleared = if args.clear_awaiting_human {
        changed = true;
        std::mem::take(&mut session.awaiting_human)
    } else if let Some((gate, _, decision)) = &relayed {
        changed = true;
        session.awaiting_human.retain(|open| open != gate);
        push_unique(&mut session.decisions, vec![decision.clone()]);
        vec![gate.clone()]
    } else {
        vec![]
    };
    let relay_for = |gate: &String| {
        relayed
            .as_ref()
            .filter(|(closed, _, _)| closed == gate)
            .map(|(_, relay, _)| relay.clone())
    };
    let open_before_additions = session.awaiting_human.clone();
    ensure!(
        args.answer.is_none() || args.resolved.len() == 1,
        "--answer answers one question: name exactly one --resolve-question"
    );
    if let (Some(answer), [question]) = (&args.answer, args.resolved.as_slice()) {
        ensure!(!answer.trim().is_empty(), "--answer must not be blank");
        // REQ-records-006 (#364): bounded like every other text the checkpoint takes; the
        // save's leak guard checks it.
        ensure_text("answer", answer)?;
        session.answers.insert(question.clone(), answer.clone());
    }
    for resolved in &args.resolved {
        let before = session.open_questions.len();
        session
            .open_questions
            .retain(|question| question != resolved);
        ensure!(
            session.open_questions.len() < before,
            "no open question has that exact text: {}",
            crate::leaks::shown("question", resolved)
        );
        changed = true;
    }
    for removed in &args.remove_completed {
        let position = session.completed.iter().position(|entry| entry == removed);
        let Some(position) = position else {
            bail!(
                "no completed entry has that exact text: {}",
                crate::leaks::shown("completed entry", removed)
            );
        };
        session.completed.remove(position);
        changed = true;
    }
    // REQ-cli-030: the gates added here hold --holds (by default the current stage) and
    // drive --drives (by default that stage's step, or nothing when no native change can
    // apply, #388).
    let native_default = native_applies(root, &session)?;
    for gate in &args.awaiting_human {
        if session.awaiting_human.contains(gate) {
            continue;
        }
        let holds = args
            .holds
            .clone()
            .unwrap_or_else(|| session.stage.current.clone());
        let drives = args.drives.clone().unwrap_or_else(|| {
            crate::humans::Drives::default_with(&holds, native_default)
                .name()
                .to_string()
        });
        session.meta.gates.retain(|meta| &meta.gate != gate);
        session.meta.gates.push(crate::session_md::GateMeta {
            gate: gate.clone(),
            holds,
            drives,
            opened: String::new(),
        });
    }
    for (list, values, label) in [
        (&mut session.decisions, args.decisions, "decision"),
        (&mut session.open_questions, args.questions, "question"),
        (&mut session.completed, args.completed, "completed work"),
        (&mut session.blockers, args.blockers, "blocker"),
        (
            &mut session.awaiting_human,
            args.awaiting_human,
            "awaiting-human gate",
        ),
    ] {
        for value in &values {
            ensure_text(label, value)?;
        }
        changed |= !values.is_empty();
        push_unique(list, values);
    }
    // A linked bug ID resolves to a bug record, by its ID or an alias (REQ-records-003).
    for bug in &args.bugs {
        crate::bugs::resolve_id(root, bug)?;
    }
    for (list, values) in [
        (&mut session.references.criteria, args.criteria),
        (&mut session.references.requirements, args.requirements),
        (&mut session.references.cases, args.cases),
        (&mut session.references.design, args.design),
        (&mut session.references.files, args.files),
        (&mut session.observations, args.observations),
        (&mut session.bugs, args.bugs),
    ] {
        changed |= !values.is_empty();
        push_unique(list, values);
    }
    // Fresh-eyes finding 12 (t382's rule): a next action set while a gate held the stage
    // describes waiting on it, so once the last open gate holding the current stage
    // closes it is stale. Unless this call gives its own, it names the gate and the
    // decision and sends the reader to `chough next`; the Timeline keeps the decision.
    if let Some((gate, holds, decision)) = &closing
        && !next_given
        && *holds == session.stage.current
        && !session
            .awaiting_human
            .iter()
            .any(|open| crate::session_md::gate(&session, open).holds == session.stage.current)
    {
        session.next_action =
            closed_gate_next_action(gate, *decision, session.native_change.as_deref());
        changed = true;
    }
    // fix-438: a dry run of a gate close checks every gate the close checks — the relay,
    // the leak guards, the native-step decision, the record render and its size bound —
    // through the same code the save runs, but writes nothing and runs no native step, and
    // reports the projected record size. Only a close can dry run: the flag requires
    // `--close-gate`.
    let dry_run_close = args.dry_run && relayed.is_some();
    let mut projected_record_bytes: Option<usize> = None;
    if changed {
        let current_stage = session.stage.current.clone();
        let opened: Vec<String> = session
            .awaiting_human
            .iter()
            .filter(|gate| !open_before_additions.contains(gate))
            .cloned()
            .collect();
        if dry_run_close {
            // Every check the save makes, before the native step runs, so a refused save
            // never follows a native write, runs here instead of the save's write.
            let (record, _redacted) = render_counted(&session)?;
            projected_record_bytes = Some(record.render().len());
            // The dry run checks the close's native step and runs none of it. A close
            // whose step already ran (--native-ran) keeps the step that ran, so the
            // projected decision matches what the real close would write.
            if native.is_none() && args.native_ran.is_none() {
                native_text = Some("no native step ran (--dry-run)".to_string());
            }
        } else {
            let queued = session.pending.len();
            queue_gate_events(
                root,
                &mut session,
                &current_stage,
                &cleared,
                &opened,
                relay_for,
            )?;
            // #508: `--clear-awaiting-human` withdraws open gates with no human decision;
            // mark each queued `gate-closed` entry as withdrawn so its Timeline line
            // renders ` (withdrawn)` and carries `withdrawn`, never reading as a human
            // decision.
            if args.clear_awaiting_human {
                let note = "cleared with --clear-awaiting-human".to_string();
                for entry in session.pending.iter_mut().skip(queued) {
                    if entry.kind == stage::GATE_CLOSED && entry.withdrawn.is_none() {
                        entry.withdrawn = Some(note.clone());
                    }
                }
            }
            if let Some(gate) = &moved {
                stage::log_gate(
                    root,
                    &mut session,
                    stage::GATE_MOVED,
                    &current_stage,
                    gate,
                    None,
                )?;
            }
            if let Some(native) = &native {
                // Every check the save makes, before the native step runs, so a refused
                // save never follows a native write.
                render_checkpoint(&session)?;
                native_report = Some(run_native_step(root, native, attested.as_ref())?);
            }
            save_checkpoint(root, &mut session)?;
        }
    }
    // REQ-cli-060 (F9): a gate close recorded the direct writes before its entry, so
    // the baseline is the records now, the close's own native step included. A failed
    // baseline write is reported and never undoes the close. A dry run writes nothing and
    // runs no native step, so it settles nothing.
    let settled = if dry_run_close {
        None
    } else {
        (changed && relayed.is_some())
            .then(|| crate::direct_writes::settle(root, session.native_change.as_deref()).err())
            .flatten()
    };
    let mut output = json!({"schema_version": 1, "saved": changed, "checkpoint": session});
    // REQ-cli-012: the session's bugs, those its checkpoint holds and those filed in it.
    output["checkpoint"]["bugs"] = json!(crate::bugs::of_session(root, &session));
    // REQ-cli-007 (#353): the checkpoint view shows the session's pull request.
    if !session.meta.pr.is_empty() {
        output["checkpoint"]["pr"] = json!(session.meta.pr);
    }
    if let Some(error) = settled {
        output["direct_writes"] = json!({"unknown": error.to_string()});
    }
    if let Some((gate, relay, _)) = &relayed {
        // A close that ran nothing says why: the step `--no-native` skipped, or that
        // the gate drives none (F12b).
        let why = native_text.as_deref().unwrap_or(DRIVES_NONE);
        let provenance = match &attested {
            Some(verified) => format!(
                "{}: verified offline against {}'s configured pubkey",
                verified.provenance_phrase(),
                attested_human_name.as_deref().unwrap_or(&relay.decided_by)
            ),
            None => RELAY_PROVENANCE.to_string(),
        };
        let mut decision_json = json!({
            "gate": gate,
            "relayed_by": relay,
            "provenance": provenance,
            "native_step": native_report.clone().unwrap_or_else(|| json!({"ran": null, "why": why})),
        });
        if let Some(verified) = &attested {
            decision_json["attestation"] = json!({
                "version": verified.version,
                "chain_digest": verified.chain_digest,
                "pq_verified": verified.pq_verified,
            });
        }
        output["relayed_decision"] = decision_json;
    }
    if dry_run_close {
        // The close was checked, not run: nothing was written and no native step ran, so
        // the report the close would have printed says so, with the size it would have
        // written (fix-438).
        output["saved"] = json!(false);
        output["dry_run"] = json!(true);
        output["projected_record_bytes"] = json!(projected_record_bytes.unwrap_or(0));
    }
    print_json(&output)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// REQ-records-010 under the writer lock: a writer that takes the lock on a tree
    /// holding a 0.5.x record refuses, so one that passed the guard before an apply
    /// restored the 0.5.x files never writes into a mixed tree.
    #[test]
    fn taking_the_lock_on_an_unmigrated_tree_refuses() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join(".chough")).unwrap();
        fs::write(root.path().join(".chough/session.json"), "{}\n").unwrap();
        let error = lock_checkpoint(root.path()).unwrap_err().to_string();
        assert!(error.contains("refused:unmigrated"), "{error}");
        release_checkpoint_locks();
    }

    /// Take `file`'s lock, waiting a bounded time (#132): a process another test thread
    /// forks inherits this process's descriptors until it execs, so a lock this test
    /// process just released can stay held for a moment under a loaded, parallel suite.
    fn lock_within(file: &fs::File, path: &Path) {
        let started = Instant::now();
        while <fs::File as fs4::FileExt>::try_lock(file).is_err() {
            assert!(
                started.elapsed() < Duration::from_secs(10),
                "the checkpoint lock stayed held for 10 seconds ({})",
                crate::records::lock_holder_text(crate::records::lock_holder(path))
            );
            std::thread::sleep(LOCK_POLL);
        }
    }

    /// Wait a bounded time until nothing holds the lock at `path`, then release it.
    fn wait_until_free(path: &Path) {
        let probe = OpenOptions::new().read(true).open(path).unwrap();
        lock_within(&probe, path);
    }

    /// DRIVE-14 (REQ-cli-032): validation, which `init` runs before it writes anything,
    /// refuses a checkpoint whose serialization is over the 1 MiB cap and names the cap.
    #[test]
    fn validation_refuses_a_checkpoint_over_the_cap() {
        // JSON escapes each control character to six bytes: 180,000 of them serialize
        // to about 1.08 MB.
        let session = new_checkpoint("\u{0001}".repeat(180_000), String::new(), vec![]);
        let refused = validate_v2(&session).unwrap_err();
        assert!(format!("{refused:#}").contains("1048576"), "{refused:#}");
        let within = new_checkpoint("\u{0001}".repeat(170_000), String::new(), vec![]);
        validate_v2(&within).unwrap();
    }

    /// #352 (s3): a busy refusal names the writer's own target when it named one, so
    /// `bug add` and `journal add` never point at a session checkpoint they do not
    /// write; with no name and no open session, the checkpoint in general.
    #[test]
    fn a_busy_refusal_names_the_writers_own_target() {
        let root = tempfile::tempdir().unwrap();
        assert_eq!(
            busy_target(root.path(), Some(".chough/bugs/")),
            ".chough/bugs/"
        );
        assert_eq!(
            busy_target(root.path(), Some("knowledge/journal/")),
            "knowledge/journal/"
        );
        assert_eq!(busy_target(root.path(), None), "the checkpoint");
    }

    #[test]
    fn a_held_checkpoint_lock_refuses_as_busy_after_the_wait() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join(".chough")).unwrap();
        let path = checkpoint_lock_path(root.path()).unwrap();
        let other = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
            .unwrap();
        lock_within(&other, &path);
        let started = Instant::now();
        let error = lock_checkpoint(root.path()).unwrap_err().to_string();
        assert!(error.starts_with("refused:checkpoint-busy"), "{error}");
        assert!(started.elapsed() >= LOCK_WAIT);
        drop(other);
        wait_until_free(&path);
        lock_checkpoint(root.path()).unwrap();
        lock_checkpoint(root.path()).unwrap();
        // The lock lives in the project (#83, DRIVE-11): only `.chough/local/`, which
        // Git ignores, is added.
        let records: Vec<_> = fs::read_dir(root.path().join(".chough"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(
            records,
            vec!["local"],
            "the lock added {records:?} to .chough"
        );
        assert_eq!(
            checkpoint_lock_path(root.path()).unwrap(),
            root.path().join(".chough/local/checkpoint.lock")
        );
        assert_eq!(
            fs::read_to_string(root.path().join(".chough/local/.gitignore")).unwrap(),
            "*\n"
        );
    }

    /// REQ-cli-040 (#132): a busy refusal names the process the lock file holds, and
    /// says when it is not running, so a lock kept by a forked child's inherited
    /// descriptor can be told from a live writer; a writer that takes the lock records
    /// its own process ID there.
    #[cfg(unix)]
    #[test]
    fn a_busy_refusal_names_the_lock_holders_process() {
        let root = tempfile::tempdir().unwrap();
        fs::create_dir_all(root.path().join(".chough")).unwrap();
        let path = checkpoint_lock_path(root.path()).unwrap();
        let other = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
            .unwrap();
        lock_within(&other, &path);
        fs::write(&path, format!("{}\n", std::process::id())).unwrap();
        let error = lock_checkpoint(root.path()).unwrap_err().to_string();
        assert!(
            error.contains(&format!("held by process {}", std::process::id())),
            "{error}"
        );
        let gone = std::process::Command::new("true").spawn().unwrap();
        let pid = gone.id();
        gone.wait_with_output().unwrap();
        fs::write(&path, format!("{pid}\n")).unwrap();
        let error = lock_checkpoint(root.path()).unwrap_err().to_string();
        assert!(
            error.contains(&format!("process {pid}, which is not running"))
                && error.contains("#132"),
            "{error}"
        );
        drop(other);
        wait_until_free(&path);
        lock_checkpoint(root.path()).unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            format!("{}\n", std::process::id())
        );
    }

    /// Issue #83 item b: in sessions mode the busy refusal names the session file the
    /// command would write, not `.chough/session.json`.
    #[test]
    fn a_busy_refusal_names_the_session_file_being_written() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        crate::sessions::run(
            &root,
            crate::sessions::SessionCommand::New {
                key: "alpha".into(),
                objective: "Ship alpha".into(),
                intent_scope: String::new(),
                modules: vec![],
            },
        )
        .unwrap();
        // `session new` took the lock in this process; hand it to another holder.
        let path = checkpoint_lock_path(&root).unwrap();
        HELD_LOCKS
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .retain(|(locked, _)| *locked != path);
        let other = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
            .unwrap();
        lock_within(&other, &path);
        let error = lock_for_update(&root).unwrap_err().to_string();
        assert!(error.starts_with("refused:checkpoint-busy"), "{error}");
        assert!(error.contains("-alpha/session.md"), "{error}");
        assert!(!error.contains(".chough/session.json"), "{error}");
        assert!(error.contains("nothing was saved"), "{error}");
        drop(other);
        wait_until_free(&path);
    }
}
