//! SpecSync change steps through Chough (REQ-cli-057, DRIVE-20): `chough change new`,
//! `answer`, `check` and `status` run the matching SpecSync step in the project root
//! and pass its standard output, standard error and exit code through unchanged.
//! Nothing under `.chough/` is read or written, except that a successful
//! `chough change new` records the change it created as the active session's native
//! change in the session checkpoint (#529), folding in `chough checkpoint
//! --native-change <id>`. `chough change approve` (REQ-cli-071)
//! does the same for the change definition approval, carrying the relay of the
//! human's decision — who decided, their words, the citation and the recording
//! agent — in SpecSync's note. `chough change send-back` (REQ-cli-095, #511)
//! does the same for a send-back of an approved change, carrying the human's
//! reason and the relay in SpecSync's reason. `chough change ready` (REQ-cli-067)
//! is not one of those steps: it prints its own report and writes nothing.
//! `chough change ship` (REQ-cli-059)
//! checks the session, its stage, its open gates and the review relay first, ships,
//! and then closes the review gate and moves the session to done with Chough's own
//! commands.

use crate::records::{self, Limits};
use anyhow::{Result, bail};
use clap::Subcommand;
use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

/// The SpecSync program, the one Chough's native reads run.
const SPECSYNC: &str = "specsync";
/// The variable and default of the native read bound, as for every native read.
const NATIVE_TIMEOUT_VARIABLE: &str = "CHOUGH_NATIVE_TIMEOUT_SECONDS";
const NATIVE_DEADLINE: Duration = Duration::from_secs(120);
const INSTALL: &str = "cargo install --locked specsync@6.6.0";

#[derive(Subcommand)]
pub(super) enum ChangeCommand {
    /// Run `specsync change new <description> … --json`.
    New {
        description: String,
        #[arg(long)]
        kind: Option<String>,
        #[arg(long = "spec")]
        specs: Vec<String>,
        #[arg(long = "path")]
        paths: Vec<String>,
        /// Declare that canonical specs do not change; needs --rationale.
        #[arg(long, requires = "rationale")]
        no_spec_change: bool,
        /// Why no canonical spec changes.
        #[arg(long, requires = "no_spec_change", allow_hyphen_values = true)]
        rationale: Option<String>,
    },
    /// Run `specsync change answer <id> <question> <answer> --json`.
    Answer {
        id: String,
        question: String,
        answer: String,
    },
    /// Run `specsync change check <id> --commit`, or without `--commit` under
    /// `--no-commit`.
    Check {
        id: String,
        /// Run the check without `--commit`, as the accept step does first to
        /// materialize requirement text (REQ-cli-057).
        #[arg(long)]
        no_commit: bool,
    },
    /// Run `specsync change status [<id>] --json` within the native read bound.
    Status { id: Option<String> },
    /// Run `specsync change audit`, keep SpecSync's own output and exit code, and
    /// append the attribution block naming the open change each finding belongs to
    /// (REQ-cli-086, #531).
    Audit,
    /// List everything still missing before approval, and name each fix (REQ-cli-067).
    Ready { id: String },
    /// Record a relayed human approval of the change definition, with the approver,
    /// their words and the citation, and pass SpecSync's output and exit code through
    /// unchanged (REQ-cli-071).
    Approve(ApproveArgs),
    /// Record a relayed human send-back of an approved change, with the human, their
    /// words, the citation and the reason, and pass SpecSync's output and exit code
    /// through unchanged (REQ-cli-095, #511).
    SendBack(SendBackArgs),
    /// Check first, run `specsync change ship <id>`, then close the review gate with its
    /// relay and move the session to done (REQ-cli-059).
    Ship(Box<ShipArgs>),
}

/// `chough change ship`: the change, and the relay of the human decision that closes
/// its open review gate after the ship.
#[derive(clap::Args)]
pub(super) struct ShipArgs {
    id: String,
    /// The open gate the relay closes after the ship, by its exact text.
    #[arg(long, conflicts_with = "list")]
    close_gate: Option<String>,
    /// A `chough gate list` list holding the gate, in place of --close-gate
    /// (REQ-cli-061); the relay then keeps that gate's summary digest.
    #[arg(long, requires = "gate")]
    list: Option<String>,
    /// The gate's number on --list.
    #[arg(long, requires = "list")]
    gate: Option<usize>,
    /// Who decided the gate.
    #[arg(long)]
    decided_by: Option<String>,
    /// Their exact words.
    #[arg(long)]
    words: Option<String>,
    /// Where and when they said them, and who relayed them.
    #[arg(long = "where")]
    place: Option<String>,
    /// The agent recording the decision.
    #[arg(long)]
    recorded_by: Option<String>,
    /// Print each step's full report after SpecSync's output, in place of the short
    /// text summary (REQ-cli-059).
    #[arg(long)]
    json: bool,
}

/// `chough change approve` (REQ-cli-071): the change, the relay of the human's
/// approval and its citation, and the agent recording it.
#[derive(clap::Args)]
pub(super) struct ApproveArgs {
    id: String,
    /// The person the approval records, as SpecSync's actor.
    #[arg(long)]
    actor: Option<String>,
    /// The approver's exact words.
    #[arg(long)]
    words: Option<String>,
    /// Where and when they said them, so the relay resolves against a real message.
    #[arg(long = "where")]
    place: Option<String>,
    /// The agent recording the decision; `chough <version>` when omitted.
    #[arg(long)]
    recorded_by: Option<String>,
    /// Channel that relayed the decision (e.g. `claude code`, `pi chat`); `yes` when omitted (#575).
    #[arg(long)]
    via: Option<String>,
    /// An extra note appended to the relay note.
    #[arg(long)]
    note: Option<String>,
}

/// `chough change send-back` (REQ-cli-095, #511): the change, the relay of the
/// human's send-back decision and its citation, the reason the approved scope is
/// wrong, and the agent recording it.
#[derive(clap::Args)]
pub(super) struct SendBackArgs {
    id: String,
    /// The person the send-back records, as SpecSync's actor.
    #[arg(long)]
    actor: Option<String>,
    /// The reason the approved scope is wrong, in the human's words.
    #[arg(long)]
    reason: Option<String>,
    /// The human's exact words.
    #[arg(long)]
    words: Option<String>,
    /// Where and when they said them, so the relay resolves against a real message.
    #[arg(long = "where")]
    place: Option<String>,
    /// The agent recording the decision; `chough <version>` when omitted.
    #[arg(long)]
    recorded_by: Option<String>,
    /// Channel that relayed the decision (e.g. `claude code`, `pi chat`); `yes` when omitted (#575).
    #[arg(long)]
    via: Option<String>,
    /// An extra note appended to the relay note.
    #[arg(long)]
    note: Option<String>,
}

/// The most lines the short summary after SpecSync's output takes (REQ-cli-059).
const SUMMARY_LINES: usize = 12;

/// Run one step and return the exit code to end with.
/// REQ-cli-057 (G1, #367): an argument SpecSync would write or echo back is checked
/// before SpecSync runs. One holding a credential, a personal value or a control
/// character is refused, naming the argument and what it holds and never the value;
/// `--redact` does not change this, since SpecSync, not Chough, would write it.
fn refuse_unshowable(arguments: &[(&str, &str)]) -> Result<()> {
    for (name, value) in arguments {
        if let Some(held) = crate::leaks::unshowable(value) {
            bail!(
                "refused:unshowable-argument: the {name} argument holds {held}, so SpecSync was not run and nothing was written.\nGive the {name} without it and run the command again."
            );
        }
    }
    Ok(())
}

/// [`crate::leaks::guard`] for a free-text value SpecSync writes into a change's records
/// (REQ-cli-057, #412). A refusal for a control character also names the leaks the value
/// holds, so one retry fixes both.
fn guard_text(field: &str, value: &mut String) -> Result<usize> {
    let local = crate::leaks::Local::current();
    let mut kinds: Vec<&str> = crate::leaks::find(local, value)
        .iter()
        .map(|found| found.kind.name())
        .collect();
    kinds.sort_unstable();
    kinds.dedup();
    crate::leaks::guard(local, field, value).map_err(|error| {
        let text = format!("{error:#}");
        if text.starts_with("refused:control-character") && !kinds.is_empty() {
            anyhow::anyhow!("{text}\nThe {field} also holds {}.", kinds.join(", "))
        } else {
            error
        }
    })
}

/// Under `--redact`, how many values Chough replaced before SpecSync ran, as one line on
/// standard error ahead of SpecSync's own output (REQ-cli-057, #412).
fn say_redacted(count: usize) {
    if count > 0 {
        eprintln!("chough: redacted {count} value(s) before SpecSync ran (--redact)");
    }
}

pub(super) fn run(root: &Path, command: ChangeCommand) -> Result<i32> {
    match &command {
        ChangeCommand::New {
            kind, specs, paths, ..
        } => {
            let mut checked: Vec<(&str, &str)> = vec![];
            if let Some(kind) = kind {
                checked.push(("kind", kind));
            }
            checked.extend(specs.iter().map(|spec| ("spec", spec.as_str())));
            checked.extend(paths.iter().map(|path| ("path", path.as_str())));
            refuse_unshowable(&checked)?;
        }
        ChangeCommand::Answer { id, question, .. } => {
            refuse_unshowable(&[("id", id), ("question", question)])?;
        }
        ChangeCommand::Check { id, .. } => refuse_unshowable(&[("id", id)])?,
        ChangeCommand::Status { id: Some(id) } => refuse_unshowable(&[("id", id)])?,
        _ => {}
    }
    let (step, arguments, read) = match command {
        ChangeCommand::New {
            mut description,
            kind,
            specs,
            paths,
            no_spec_change,
            mut rationale,
        } => {
            // REQ-cli-057 (#412): SpecSync writes these into the change's committed
            // records, so they are checked as any written value is, before it runs.
            let mut redacted = guard_text("description", &mut description)?;
            if let Some(rationale) = rationale.as_mut() {
                redacted += guard_text("rationale", rationale)?;
            }
            say_redacted(redacted);
            let mut arguments = vec!["change".to_string(), "new".into(), description];
            if let Some(kind) = kind {
                arguments.extend(["--kind".into(), kind]);
            }
            for spec in specs {
                arguments.extend(["--spec".into(), spec]);
            }
            for path in paths {
                arguments.extend(["--path".into(), path]);
            }
            if no_spec_change {
                arguments.push("--no-spec-change".into());
            }
            if let Some(rationale) = rationale {
                arguments.extend(["--rationale".into(), rationale]);
            }
            arguments.push("--json".into());
            ("new", arguments, false)
        }
        ChangeCommand::Answer {
            id,
            question,
            mut answer,
        } => (
            "answer",
            vec![
                "change".into(),
                "answer".into(),
                id,
                question,
                {
                    // REQ-cli-057 (#412): checked as the description is.
                    say_redacted(guard_text("answer", &mut answer)?);
                    answer
                },
                "--json".into(),
            ],
            false,
        ),
        ChangeCommand::Check { id, no_commit } => {
            // #526: the materialize commit takes every tracked edit in the tree, so an
            // unrelated uncommitted file would ride along into the change's commit.
            // Refuse before SpecSync runs; nothing is written or committed on it.
            refuse_unrelated_uncommitted(root, &id)?;
            let mut arguments = vec!["change".to_string(), "check".into(), id];
            if !no_commit {
                arguments.push("--commit".into());
            }
            ("check", arguments, false)
        }
        ChangeCommand::Ship(args) => return ship(root, *args),
        ChangeCommand::Approve(args) => return approve(root, args),
        ChangeCommand::SendBack(args) => return send_back(root, args),
        ChangeCommand::Audit => return audit(root),
        ChangeCommand::Ready { id } => return crate::ready::run(root, &id),
        ChangeCommand::Status { id } => {
            let mut arguments = vec!["change".to_string(), "status".into()];
            arguments.extend(id);
            arguments.push("--json".into());
            ("status", arguments, true)
        }
    };
    let rerun = rerun(step, &arguments);
    if read {
        status(root, &arguments, &rerun)
    } else {
        write(root, step, &arguments)
    }
}

/// The change ID SpecSync's `change new` JSON reports, when it reports one.
fn new_change_id(stdout: &[u8]) -> Option<String> {
    serde_json::from_slice::<serde_json::Value>(stdout)
        .ok()
        .and_then(|value| {
            value
                .pointer("/change/id")
                .and_then(|id| id.as_str())
                .map(String::from)
        })
}

/// The change a write step names: the ID argument of `answer` and `check`.
fn named_change<'a>(step: &str, arguments: &'a [String]) -> Option<&'a str> {
    matches!(step, "answer" | "check")
        .then(|| arguments.get(2).map(String::as_str))
        .flatten()
}

/// The `chough change status` command a retry runs, as typed.
fn rerun(step: &str, arguments: &[String]) -> String {
    let mut command = format!("chough change {step}");
    if step == "status"
        && let Some(id) = arguments.get(2).filter(|argument| *argument != "--json")
    {
        command.push(' ');
        command.push_str(id);
    }
    command
}

/// The refusal for a SpecSync that cannot be started.
fn not_started(step: &str, error: &io::Error) -> anyhow::Error {
    anyhow::anyhow!(
        "specsync could not be started ({error}), so nothing ran. Install it with `{INSTALL}` (README, Install the toolchain), then run `chough change {step}` again with the same arguments."
    )
}

/// A write step: never stopped by the native read bound. A stop signal to Chough still
/// stops SpecSync and its descendants (FLOW-14).
fn write(root: &Path, step: &str, arguments: &[String]) -> Result<i32> {
    // REQ-cli-060: what the records were before this step, against the baseline.
    let before = named_change(step, arguments)
        .and_then(|change| crate::direct_writes::before_step(root, change));
    let affected_paths_before = affected_paths_context(root, step, arguments);
    // #528: a refused check must leave the tree and the index as they were, so
    // the pre-check state is captured before SpecSync runs and put back when
    // the check fails after SpecSync started writing.
    let pre_check = if step == "check" {
        CheckSnapshot::capture(root)
    } else {
        PreCheck::Outside
    };
    let mut command = Command::new(SPECSYNC);
    command.args(arguments).current_dir(root);
    let output =
        records::run_owned(&mut command, None).map_err(|error| not_started(step, &error))?;
    // The step was Chough's, whatever its exit: the baseline follows it. A failed
    // baseline write is not reported here, so SpecSync's bytes stay unchanged.
    if let Some(before) = before {
        let _ = crate::direct_writes::after_step(root, before);
    } else if step == "new"
        && let Some(change) = new_change_id(&output.stdout)
    {
        let _ = crate::direct_writes::created(root, &change);
    }
    // REQ-cli-087 (fix-543): a change that already holds deltas when `change new`
    // succeeds — a resumed or re-created change — is checked against the
    // requirement-ID registry before its output passes through, so a collision is
    // named here, before anything materializes. In the usual flow the new change
    // holds no delta yet, and the check finds nothing to compare.
    if step == "new"
        && output.status.success()
        && let Some(change) = new_change_id(&output.stdout)
        && let Some(refusal) = crate::ready::req_id_refusal(root, &change)
    {
        bail!("{refusal}");
    }
    pass_through(&output.stdout, &output.stderr)?;
    let code = exit_code(output.status.code(), signal(&output.status));
    // CLI-2 (REQ-cli-076): on success, one stderr Next: line teaches the
    // chough-native next steps and the human-decision wrapper. Stdout stays SpecSync's
    // bytes, so JSON callers never see it.
    if code == 0 {
        if let Some(note) = affected_paths_before
            .as_ref()
            .and_then(|context| affected_paths_notice(root, context))
        {
            let mut err = crate::records::Quiet(io::stderr().lock());
            let _ = writeln!(err, "{note}");
            let _ = err.flush();
        }
        if matches!(step, "new" | "answer") {
            // #529: a successful `chough change new` records the change it created as
            // the active session's native change before the Next: line, so the line
            // says what the session now holds. Nothing here changes SpecSync's bytes
            // or exit code.
            let recorded = step == "new" && record_created_change(root, &output.stdout);
            teach_next(step, arguments, &output.stdout, recorded);
        } else {
            teach_wrapped(&output.stdout, &output.stderr);
        }
        if step == "check"
            && let Some(change) = named_change(step, arguments)
        {
            say_lag(root, change);
        }
    } else {
        // #528: the check failed. A captured pre-check state goes back exactly
        // and the note names the cause's source and the command to run again;
        // a repository whose state could not be captured, or re-read after the
        // refusal, says the refusal passed through unprotected, never silently.
        let note = match pre_check {
            PreCheck::Captured(snapshot) => match snapshot.restore() {
                Ok(Some(restore)) => Some(restore_note(arguments, &restore)),
                Ok(None) => None,
                Err(problem) => Some(unprotected_note(arguments, &problem)),
            },
            PreCheck::Unprotected(problem) => Some(unprotected_note(arguments, &problem)),
            PreCheck::Outside => None,
        };
        if let Some(note) = note {
            let mut err = crate::records::Quiet(io::stderr().lock());
            let _ = writeln!(err, "{note}");
            let _ = err.flush();
        }
        // #530: a refused step's stderr carries the re-run hint ("... then re-run
        // specsync change check <id>"); annotate it too, on every exit.
        teach_wrapped(&output.stdout, &output.stderr);
    }
    Ok(code)
}

/// #528: the tree and index state before a `check`, captured so a refused
/// check can be undone exactly. SpecSync's check writes the materialized
/// requirement text, its history fragment and the change's records, stages
/// them and commits; when that commit is refused - a pre-commit hook, for
/// example - the half-written state would otherwise stay staged with the
/// change at verifying, and every rerun fails the same way. Chough restores
/// what it captured instead: the index's own bytes, every dirty path's
/// captured state - a file's bytes or a symlink's target - and the worktree
/// of paths that were clean before.
struct CheckSnapshot {
    /// The repository top level; porcelain paths resolve against it.
    top: PathBuf,
    /// Porcelain state of every dirty path before the step: path -> "XY" code.
    dirty: BTreeMap<String, String>,
    /// Each dirty path's captured state; a path deleted before the step has
    /// none, and a path with no bytes to restore is `Saved::Skipped`.
    saved: BTreeMap<String, Saved>,
    /// The index file's bytes, when it existed before the step.
    index: Option<Vec<u8>>,
    /// The Git directory holding the index.
    git_dir: PathBuf,
}

/// What a refused check's restore did: the paths put back and, when the
/// restore could not finish, why.
struct Restore {
    reverted: Vec<String>,
    warnings: Vec<String>,
}

/// What a check's pre-state capture found: `Outside` when the project is not
/// inside a Git work tree (nothing to protect, nothing to say), `Unprotected`
/// when it is but the state could not be captured (a refusal then passes
/// through unprotected, with a note saying so), or `Captured` (a refusal is
/// restored exactly).
enum PreCheck {
    Outside,
    Unprotected(String),
    Captured(CheckSnapshot),
}

/// The per-file capture cap: a dirty file over it is left out of the snapshot
/// and the refused check says so, instead of reading it all into memory.
const CAPTURE_CAP: u64 = 64 * 1024 * 1024;

/// One dirty path's state before the step: a regular file's content, a
/// symlink's target, or the reason the path was left out of the capture.
enum Saved {
    File(Vec<u8>),
    Symlink(std::path::PathBuf),
    Skipped(String),
}

/// One dirty path's worktree state at restore time.
enum Now {
    Absent,
    Link(std::path::PathBuf),
    File(Vec<u8>),
    Other,
}

impl CheckSnapshot {
    /// Capture the state before a check: `Outside` when `root` is not inside a
    /// Git work tree (nothing to protect, nothing to say, as before),
    /// `Unprotected` when it is but the state could not be captured (a refusal
    /// then passes through unprotected, with a note saying so), or `Captured`
    /// (a refusal is restored exactly).
    ///
    /// Known limitation: `git status` does not list gitignored paths, so files
    /// SpecSync writes under an ignored path (its hash cache
    /// `.specsync/hashes.json`, its lock `.specsync/change.lock`) are not
    /// restored, and an empty folder SpecSync created may remain; both are
    /// regenerated locally and are outside the tree and the index.
    fn capture(root: &Path) -> PreCheck {
        if !git_inside(root) {
            return PreCheck::Outside;
        }
        match snapshot(root) {
            Ok(snapshot) => PreCheck::Captured(snapshot),
            Err(problem) => PreCheck::Unprotected(problem),
        }
    }

    /// Put the index and the worktree back. `Ok(None)` when the tree already
    /// matches the snapshot; otherwise the reverted paths and any warning from
    /// a restore that could not finish. `Err` when the tree could not be
    /// re-read after the refusal, so nothing was put back.
    fn restore(&self) -> Result<Option<Restore>, String> {
        let after = status_map(&self.top).map_err(|problem| {
            format!("the tree could not be re-read after the refusal ({problem})")
        })?;
        let mut reverted: Vec<String> = Vec::new();
        let mut warnings: Vec<String> = Vec::new();

        // The index goes back to its exact pre-step bytes first, so every
        // worktree restore below reads the pre-step index.
        let index_path = self.git_dir.join("index");
        match &self.index {
            Some(bytes) => {
                // A temp file renamed over the index: a crash mid-write
                // cannot corrupt the index itself.
                let temp = self
                    .git_dir
                    .join(format!("index.{}-chough-restore", std::process::id()));
                match std::fs::write(&temp, bytes)
                    .and_then(|()| std::fs::rename(&temp, &index_path))
                {
                    Ok(()) => {}
                    Err(error) => {
                        let _ = std::fs::remove_file(&temp);
                        warnings.push(format!("the index could not be restored ({error})"));
                    }
                }
            }
            // A repository that had no index keeps none: the one SpecSync
            // staged into goes away with its staged files.
            None if index_path.exists() => {
                if let Err(error) = std::fs::remove_file(&index_path) {
                    warnings.push(format!(
                        "the index SpecSync created could not be removed ({error})"
                    ));
                }
            }
            None => {}
        }

        // After the restore, the index lists exactly the pre-step entries: a
        // path it holds was tracked before the step.
        let tracked: Option<std::collections::HashSet<String>> =
            git_text(&self.top, &["ls-files", "-z"]).ok().map(|text| {
                text.split('\0')
                    .filter(|path| !path.is_empty())
                    .map(String::from)
                    .collect()
            });
        if tracked.is_none() {
            warnings.push("the pre-step index could not be listed".to_string());
        }

        let mut paths: Vec<&String> = after.keys().chain(self.dirty.keys()).collect();
        paths.sort();
        paths.dedup();
        let mut from_head: Vec<String> = Vec::new();
        for path in paths {
            let file = self.top.join(path);
            match self.dirty.get(path) {
                // Dirty before the step: its captured state is the truth.
                Some(_) => match self.saved.get(path) {
                    Some(entry) => match restore_saved(&file, entry) {
                        Ok(true) => reverted.push(path.to_string()),
                        Ok(false) => {}
                        Err(problem) => warnings.push(problem),
                    },
                    // Deleted before the step: it stays deleted.
                    None => {
                        if file.symlink_metadata().is_ok() {
                            match std::fs::remove_file(&file) {
                                Ok(()) => reverted.push(path.to_string()),
                                Err(error) => {
                                    warnings.push(format!("{path} could not be removed ({error})"))
                                }
                            }
                        }
                    }
                },
                // Clean or absent before: tracked means clean and in HEAD, so
                // HEAD's bytes are the pre-step worktree; a path HEAD does not
                // hold is one SpecSync created and goes away again.
                None => match &tracked {
                    Some(tracked) if tracked.contains(path) => from_head.push(path.clone()),
                    Some(_) => {
                        if file.symlink_metadata().is_ok() {
                            match std::fs::remove_file(&file) {
                                Ok(()) => reverted.push(path.clone()),
                                Err(error) => {
                                    warnings.push(format!("{path} could not be removed ({error})"))
                                }
                            }
                        }
                    }
                    None => warnings.push(format!(
                        "{path} was left alone: the pre-step index could not be listed"
                    )),
                },
            }
        }
        // One restore per batch of paths; the pathspecs resolve from the top.
        for batch in from_head.chunks(64) {
            let output = Command::new("git")
                .args(["restore", "--source=HEAD", "--worktree", "--"])
                .args(batch.iter().map(String::as_str))
                .current_dir(&self.top)
                .output();
            match output {
                Ok(result) if result.status.success() => {
                    reverted.extend(batch.iter().cloned());
                }
                _ => warnings.push(format!(
                    "{} file(s) could not be restored from HEAD",
                    batch.len()
                )),
            }
        }
        if reverted.is_empty() && warnings.is_empty() {
            return Ok(None);
        }
        Ok(Some(Restore { reverted, warnings }))
    }
}

/// Whether `root` sits inside a Git work tree.
fn git_inside(root: &Path) -> bool {
    Command::new("git")
        .args(["rev-parse", "--is-inside-work-tree"])
        .current_dir(root)
        .output()
        .map(|output| output.status.success())
        .unwrap_or(false)
}

/// The full pre-step capture: the Git directory, the top level, the dirty
/// paths with their captured states, and the index's bytes.
fn snapshot(root: &Path) -> Result<CheckSnapshot, String> {
    let git_dir = PathBuf::from(
        git_text(root, &["rev-parse", "--absolute-git-dir"])
            .map_err(|problem| format!("the repository could not be located: {problem}"))?,
    );
    let top = PathBuf::from(
        git_text(root, &["rev-parse", "--show-toplevel"])
            .map_err(|problem| format!("the repository could not be located: {problem}"))?,
    );
    let dirty = status_map(&top)?;
    let mut saved: BTreeMap<String, Saved> = BTreeMap::new();
    for path in dirty.keys() {
        let file = top.join(path);
        let meta = match std::fs::symlink_metadata(&file) {
            // Deleted before the step: there is nothing to capture.
            Err(_) => continue,
            Ok(meta) => meta,
        };
        let entry = if meta.file_type().is_symlink() {
            match std::fs::read_link(&file) {
                Ok(target) => Saved::Symlink(target),
                Err(error) => Saved::Skipped(format!("its link could not be read ({error})")),
            }
        } else if meta.is_dir() {
            // A directory - a submodule, which has no bytes to restore: the
            // refused check leaves it alone and says so.
            Saved::Skipped("a dirty directory (a submodule?) has no bytes to restore".to_string())
        } else if meta.len() > CAPTURE_CAP {
            Saved::Skipped(format!(
                "it is over the {} MiB capture cap",
                CAPTURE_CAP / 1024 / 1024
            ))
        } else {
            match std::fs::read(&file) {
                Ok(content) => Saved::File(content),
                // Unreadable before the step - permissions, a transient I/O
                // error: record the miss so the restore leaves the file
                // alone instead of reading the missing capture as a
                // deletion and removing the agent's file.
                Err(error) => {
                    Saved::Skipped(format!("could not be read before the step ({error})"))
                }
            }
        };
        saved.insert(path.clone(), entry);
    }
    let index = std::fs::read(git_dir.join("index")).ok();
    Ok(CheckSnapshot {
        top,
        dirty,
        saved,
        index,
        git_dir,
    })
}

/// One dirty path's worktree state at restore time.
fn now_of(path: &Path) -> Now {
    match std::fs::symlink_metadata(path) {
        Err(_) => Now::Absent,
        Ok(meta) if meta.file_type().is_symlink() => std::fs::read_link(path)
            .map(Now::Link)
            .unwrap_or(Now::Other),
        Ok(meta) if meta.is_dir() => Now::Other,
        Ok(_) => std::fs::read(path).map(Now::File).unwrap_or(Now::Other),
    }
}

/// Put one dirty path back to its captured state: `Ok(true)` when it changed,
/// `Ok(false)` when it already matched, `Err(reason)` when it was left alone.
fn restore_saved(path: &Path, saved: &Saved) -> Result<bool, String> {
    let shown = path.display();
    match (saved, now_of(path)) {
        (Saved::Skipped(reason), _) => Err(format!("{shown} was left alone: {reason}")),
        (Saved::Symlink(target), Now::Link(now)) if now == *target => Ok(false),
        (Saved::Symlink(target), Now::Link(_) | Now::File(_) | Now::Absent) => {
            if path.symlink_metadata().is_ok() {
                std::fs::remove_file(path)
                    .map_err(|error| format!("{shown} could not be removed ({error})"))?;
            }
            create_symlink(target, path)
                .map_err(|error| format!("{shown} could not be re-linked ({error})"))?;
            Ok(true)
        }
        (Saved::File(bytes), Now::File(now)) if now == *bytes => Ok(false),
        (Saved::File(bytes), Now::Absent | Now::File(_)) => {
            write_restored(path, bytes)
                .map_err(|error| format!("{shown} could not be restored ({error})"))?;
            Ok(true)
        }
        // A link now where a file was: unlink it first, never write through.
        (Saved::File(bytes), Now::Link(_)) => {
            std::fs::remove_file(path)
                .map_err(|error| format!("{shown} could not be unlinked ({error})"))?;
            write_restored(path, bytes)
                .map_err(|error| format!("{shown} could not be restored ({error})"))?;
            Ok(true)
        }
        (_, Now::Other) => Err(format!(
            "{shown} was left alone: it is neither a file nor a link"
        )),
    }
}

/// Create a symlink at `link` pointing at `target`.
#[cfg(unix)]
fn create_symlink(target: &Path, link: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

/// Create a symlink at `link` pointing at `target`.
#[cfg(not(unix))]
fn create_symlink(_target: &Path, _link: &Path) -> std::io::Result<()> {
    Err(std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "symlinks are not supported on this platform",
    ))
}

/// #528 review: the note a refusal inside Git prints when the pre-check state
/// could not be captured or the tree could not be re-read: the refusal passes
/// through unprotected, and why - never silently.
fn unprotected_note(arguments: &[String], problem: &str) -> String {
    let id = arguments.get(2).map(String::as_str).unwrap_or("<id>");
    let mut command = format!("chough change check {id}");
    if !arguments.iter().any(|argument| argument == "--commit") {
        command.push_str(" --no-commit");
    }
    format!(
        "chough: the check was refused, but Chough could not restore the tree ({problem}), so the refusal passes through unprotected and the tree may still hold SpecSync's writes; fix the cause in SpecSync's error above, check `git status`, then run `{command}` again."
    )
}

/// #528: the stderr note a refused check's restore prints, naming what went
/// back, that SpecSync's error above holds the cause, and the command to run
/// again.
fn restore_note(arguments: &[String], restore: &Restore) -> String {
    let id = arguments.get(2).map(String::as_str).unwrap_or("<id>");
    let mut command = format!("chough change check {id}");
    if !arguments.iter().any(|argument| argument == "--commit") {
        command.push_str(" --no-commit");
    }
    match restore.warnings.as_slice() {
        [] => {
            let shown: Vec<&str> = restore
                .reverted
                .iter()
                .map(String::as_str)
                .take(8)
                .collect();
            let mut detail = format!(
                "{} path(s) reverted: {}",
                restore.reverted.len(),
                shown.join(", ")
            );
            if restore.reverted.len() > shown.len() {
                detail.push_str(&format!(
                    " and {} more",
                    restore.reverted.len() - shown.len()
                ));
            }
            format!(
                "chough: the check was refused after SpecSync had started writing, so Chough restored the tree and the index to their pre-check state ({detail}). SpecSync's error above names the cause; the change is back to its pre-check state and the check can run again: {command}."
            )
        }
        warnings => format!(
            "chough: the check was refused and Chough could not finish restoring the tree: {}; run `git status` to see what remains, fix the cause in SpecSync's error above, then run `{command}` again.",
            warnings.join("; ")
        ),
    }
}

/// Run a Git read at `dir`, returning its trimmed standard output, or the
/// reason it could not be read: Git could not run, it failed, or it replied
/// in non-UTF-8 bytes.
fn git_text(dir: &Path, arguments: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(arguments)
        .current_dir(dir)
        .output()
        .map_err(|error| format!("git could not be started ({error})"))?;
    if !output.status.success() {
        return Err(format!(
            "git {} exited with {what}",
            arguments.join(" "),
            what = output.status
        ));
    }
    String::from_utf8(output.stdout)
        .map(|text| text.trim_end().to_string())
        .map_err(|_| format!("git {} replied in non-UTF-8 bytes", arguments.join(" ")))
}

/// `git status --porcelain=v1 -z -uall --no-renames` as path -> "XY" state
/// codes. Porcelain paths resolve against the repository top level. Err names
/// why the state could not be read, including a path that is not valid UTF-8.
fn status_map(dir: &Path) -> Result<BTreeMap<String, String>, String> {
    let output = Command::new("git")
        .args(["status", "--porcelain=v1", "-z", "-uall", "--no-renames"])
        .current_dir(dir)
        .output()
        .map_err(|error| format!("git status could not be started ({error})"))?;
    if !output.status.success() {
        return Err(format!("git status exited with {}", output.status));
    }
    let text = String::from_utf8(output.stdout)
        .map_err(|_| "git status listed a path that is not valid UTF-8".to_string())?;
    let mut map = BTreeMap::new();
    for entry in text.split('\0') {
        // Each entry is "XY <path>"; --no-renames keeps one path per entry.
        if entry.len() > 3 && entry.as_bytes()[2] == b' ' {
            map.insert(entry[3..].to_string(), entry[..2].to_string());
        }
    }
    Ok(map)
}

/// Write restored bytes back, creating the folder a created file needs.
fn write_restored(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, bytes)
}

/// #509: pre-write state for `chough change answer <id> affected_paths <value>`.
struct AffectedPathsAnswer {
    previous_count: usize,
    supplied: Vec<String>,
}

fn affected_paths_context(
    root: &Path,
    step: &str,
    arguments: &[String],
) -> Option<AffectedPathsAnswer> {
    if step != "answer" || arguments.get(3).map(String::as_str) != Some("affected_paths") {
        return None;
    }
    let id = arguments.get(2)?.as_str();
    let value = arguments.get(4)?.as_str();
    let previous_count = existing_affected_paths_count(root, id);
    let supplied = value
        .split(',')
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .map(str::to_string)
        .collect();
    Some(AffectedPathsAnswer {
        previous_count,
        supplied,
    })
}

fn existing_affected_paths_count(root: &Path, id: &str) -> usize {
    if id.is_empty() || id.contains('/') || id.contains('\\') || id.contains("..") {
        return 0;
    }
    let path = root.join(".specsync/changes").join(id).join("state.json");
    let Ok(text) = std::fs::read_to_string(path) else {
        return 0;
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
        return 0;
    };
    value
        .get("affected_paths")
        .and_then(serde_json::Value::as_array)
        .map_or(0, Vec::len)
}

/// #526: how many unrelated uncommitted files the refusal lists before it counts the
/// rest; the command itself is never cut, only other text around it.
const UNRELATED_LIST_LIMIT: usize = 20;

/// #526: `chough change check` runs `specsync change check --commit`, whose materialize
/// commit carries every tracked edit in the tree, so an unrelated uncommitted file
/// would ride along into the change's commit. Before SpecSync runs, Chough therefore
/// refuses when the working tree holds uncommitted changes outside the change's own:
/// its declared paths, Chough's records under `.chough/`, the change's own SpecSync
/// workspace and the specs it materializes. It names the files and gives the command;
/// nothing is written or committed on that refusal. A change record Chough cannot read,
/// or a tree Git cannot read, is left to SpecSync's own check to report.
fn refuse_unrelated_uncommitted(root: &Path, id: &str) -> Result<()> {
    let Some((declared, specs)) = declared_change_scope(root, id) else {
        return Ok(());
    };
    let output = Command::new("git")
        .args(["status", "--porcelain=v1", "-z", "--untracked-files=all"])
        .current_dir(root)
        .output();
    let Ok(output) = output else { return Ok(()) };
    if !output.status.success() {
        return Ok(());
    }
    let status = String::from_utf8_lossy(&output.stdout);
    let prefix = records::repository_prefix(root);
    let unrelated: Vec<(String, bool)> = uncommitted_files(&status)
        .into_iter()
        .map(|(path, untracked)| (records::from_project(&prefix, &path), untracked))
        .filter(|(path, _)| !uncommitted_allowed(path, id, &declared, &specs))
        .collect();
    if unrelated.is_empty() {
        return Ok(());
    }
    let shown: Vec<String> = unrelated
        .iter()
        .take(UNRELATED_LIST_LIMIT)
        .map(|(path, _)| format!("  {path}"))
        .collect();
    let mut message = format!(
        "refused:unrelated-uncommitted: {} uncommitted file(s) sit outside the change's declared paths, Chough's records under .chough/, and the change's own SpecSync workspace and materialized specs, so the materialize commit would carry them; SpecSync was not run and nothing was written or committed:\n{}",
        unrelated.len(),
        shown.join("\n")
    );
    if unrelated.len() > UNRELATED_LIST_LIMIT {
        message.push_str(&format!(
            "\n  ... and {} more (git status --porcelain)",
            unrelated.len() - UNRELATED_LIST_LIMIT
        ));
    }
    let stash = if unrelated.iter().any(|(_, untracked)| *untracked) {
        "git stash push -u -- <files>"
    } else {
        "git stash push -- <files>"
    };
    message.push_str(&format!(
        "\nCommit them first, or keep them out with `{stash}`, then run `chough change check {id}` again."
    ));
    bail!(message)
}

/// #526: the change's declared paths and affected specs from its `state.json`, or
/// `None` when Chough cannot read the record and SpecSync's own check must report it.
fn declared_change_scope(root: &Path, id: &str) -> Option<(Vec<String>, Vec<String>)> {
    if id.is_empty() || id.contains('/') || id.contains('\\') || id.contains("..") {
        return None;
    }
    let path = root.join(".specsync/changes").join(id).join("state.json");
    let text = std::fs::read_to_string(path).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    let strings = |key: &str| {
        value
            .get(key)
            .and_then(serde_json::Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    };
    Some((strings("affected_paths"), strings("affected_specs")))
}

/// #526: the (path, untracked) pairs of a `git status --porcelain=v1 -z
/// --untracked-files=all` listing. A rename or copy carries its old path as a second
/// NUL-terminated field, and both sides count: the commit records them both.
fn uncommitted_files(status: &str) -> Vec<(String, bool)> {
    let mut fields = status.split('\0').peekable();
    let mut files = Vec::new();
    while let Some(field) = fields.next() {
        if field.len() < 4 {
            continue;
        }
        let codes = &field[..2];
        let path = &field[3..];
        if path.is_empty() {
            continue;
        }
        files.push((path.to_string(), codes == "??"));
        if codes.contains('R') || codes.contains('C') {
            if let Some(old) = fields.peek()
                && !old.is_empty()
            {
                files.push((old.to_string(), false));
            }
            fields.next();
        }
    }
    files
}

/// #526: whether an uncommitted path belongs to the change itself: one of its declared
/// paths, Chough's own records, its own SpecSync workspace, or a spec it materializes
/// (a spec folder may spell `-` as `_`, as #397 describes).
fn uncommitted_allowed(path: &str, id: &str, declared: &[String], specs: &[String]) -> bool {
    let within = |prefix: &str| {
        let prefix = prefix.trim_end_matches('/');
        path == prefix || path.starts_with(&format!("{prefix}/"))
    };
    within(".chough")
        || within(&format!(".specsync/changes/{id}"))
        || declared.iter().any(|declared| within(declared))
        || specs.iter().any(|spec| {
            within(&format!("specs/{spec}"))
                || within(&format!("specs/{}", spec.replace('-', "_")))
                || within(&format!("specs/{}", spec.replace('_', "-")))
        })
}

/// #509: when `chough change answer <id> affected_paths <value>` succeeds, note on
/// stderr if it replaced previously declared paths, or warn if none of the supplied
/// paths exist on disk and none were previously declared.
fn affected_paths_notice(root: &Path, answer: &AffectedPathsAnswer) -> Option<String> {
    if answer.previous_count > 0 {
        return Some(format!(
            "chough: replaced {} declared affected_paths with {} path(s)",
            answer.previous_count,
            answer.supplied.len()
        ));
    }
    if !answer.supplied.is_empty() && !answer.supplied.iter().any(|path| root.join(path).exists()) {
        return Some(
            "chough: warning: none of the supplied affected_paths exist on disk; check the paths before approving"
                .to_string(),
        );
    }
    None
}

/// #529: record the change `chough change new` created as the active session's native
/// change, folding in `chough checkpoint --native-change <id>` (REQ-cli-057): the id
/// comes from SpecSync's own creation reply, so the status read that guards a hand-typed
/// id is not repeated, and the recorded `no_native_change` reason is removed as
/// recording a native change always does (REQ-cli-007). Returns whether the session now
/// records this change, for the Next: line. Nothing here changes SpecSync's output or
/// exit code: no open session, an id the reply does not report or that is not a valid
/// change ID, a session that already drives another change, and a save the record
/// refuses each leave the checkpoint as it was and say so on standard error.
fn record_created_change(root: &Path, stdout: &[u8]) -> bool {
    let Some(id) = serde_json::from_slice::<serde_json::Value>(stdout)
        .ok()
        .and_then(|value| {
            value
                .pointer("/change/id")
                .and_then(|id| id.as_str())
                .map(String::from)
        })
    else {
        // The reply reports no change id: the command behaves as before, and the Next:
        // line names the manual record.
        return false;
    };
    if !records::valid_change_id(&id) {
        eprintln!(
            "chough: warning: SpecSync's reply reports a change id that is not a valid change ID ({}), so the session is unchanged; record the change with `chough checkpoint --native-change <id>` when it holds a valid id.",
            crate::leaks::shown("change id", &id)
        );
        return false;
    }
    let mut session = match crate::checkpoint::read_checkpoint(root) {
        Ok(session) => session,
        // No open session, or a record that cannot be read: nothing to record on. The
        // Next: line still names the manual record.
        Err(_) => return false,
    };
    match session.native_change.as_deref() {
        // The session already records this change: a rerun changes nothing.
        Some(held) if held == id => return true,
        // The session drives another change: never rebind it silently.
        Some(held) => {
            eprintln!(
                "chough: warning: the session records native change {held}; the created change {id} was not recorded, and the session is unchanged. When this change is the one the session drives, record it with `chough checkpoint --native-change {id}`."
            );
            return false;
        }
        None => {}
    }
    session.native_change = Some(id.clone());
    // A session with a native change no longer says it needs none (REQ-cli-007).
    session.no_native_change = None;
    if let Err(error) = crate::checkpoint::save_checkpoint(root, &mut session) {
        eprintln!(
            "chough: warning: the created change {id} was not recorded as the session's native change ({error:#}); run `chough checkpoint --native-change {id}` to record it."
        );
        return false;
    }
    true
}

/// CLI-2 (REQ-cli-076): the one stderr Next: line after a successful
/// `chough change new` or `chough change answer`. It names the chough-native next steps
/// and the human-decision wrapper, and an authorized self-driven run's own actor; a
/// failure names nothing, and stdout is never touched. A change id SpecSync did not
/// report is named by the placeholder. After #529 a successful `chough change new`
/// records the change as the session's native change, and its line says so in place of
/// the manual record step.
fn teach_next(step: &str, arguments: &[String], stdout: &[u8], recorded: bool) {
    let id = if step == "new" {
        serde_json::from_slice::<serde_json::Value>(stdout)
            .ok()
            .and_then(|value| {
                value
                    .pointer("/change/id")
                    .and_then(|id| id.as_str())
                    .map(String::from)
            })
            .unwrap_or_else(|| "<id>".to_string())
    } else {
        named_change(step, arguments).unwrap_or("<id>").to_string()
    };
    let steps = if step == "new" {
        if recorded {
            format!(
                "Recorded this change as the session's native change. Answer questions with `chough change answer {id} <question> \"<answer>\"`, then run `chough change ready {id}`."
            )
        } else {
            format!(
                "Record this change with `chough checkpoint --native-change {id}`, answer questions with `chough change answer {id} <question> \"<answer>\"`, then run `chough change ready {id}`."
            )
        }
    } else {
        format!(
            "Answer remaining questions with `chough change answer {id} <question> \"<answer>\"` or run `chough change ready {id}`."
        )
    };
    let next = format!(
        "{steps} For a human scope decision use `chough checkpoint --awaiting-human \"Approve the scope of {id}\" --drives approve`; on an authorized self-driven run, record your own actor."
    );
    let mut err = crate::records::Quiet(io::stderr().lock());
    let _ = writeln!(err, "Next: {next}");
    let _ = err.flush();
}

/// #476 / DRIVE-21: when a native document hands off with a raw `specsync change`
/// command for a wrapped step, Chough annotates it on stderr with the chough-native
/// command, so an agent following the last name it reads still runs the step whose
/// records land in Chough's gates. #530 widens the net to the `check`, `ship` and
/// `new` steps the audit found still named raw, and to refused steps, whose stderr
/// carries the re-run hint; `ship-status` is an unwrapped step with no chough
/// wrapper and is never labeled as `ship`. Stdout stays SpecSync's bytes, and a
/// document naming no native handoff is annotated with nothing.
fn teach_wrapped(stdout: &[u8], stderr: &[u8]) {
    let mut text = String::from_utf8_lossy(stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(stderr));
    let mut steps = Vec::new();
    if names_native_step(&text, "answer") {
        steps.push("answer with `chough change answer <id> <question> \"<answer>\"`");
    }
    if names_native_step(&text, "approve") {
        steps.push("approve with `chough change approve <id> --actor <who> --words \"<words>\" --where <citation> --recorded-by <who>`");
    }
    if names_native_step(&text, "check") {
        steps.push("check with `chough change check <id>`");
    }
    if names_native_step(&text, "ship") {
        steps.push("ship with `chough change ship <id> --close-gate \"<gate>\"`");
    }
    if names_native_step(&text, "new") {
        steps.push("open the change with `chough change new \"<summary>\" ...`");
    }
    if steps.is_empty() {
        return;
    }
    let mut err = crate::records::Quiet(io::stderr().lock());
    let _ = writeln!(
        err,
        "Next: the output above names `specsync change` commands; {} so the records land in Chough's gates.",
        steps.join(", and ")
    );
    let _ = err.flush();
}

/// Whether `text` names the native step `specsync change <step>` at a word boundary.
/// `ship` never counts the separate unwrapped `ship-status` step (#530): Chough has
/// no `change ship-status` wrapper, so naming it must not draw a `ship` annotation.
/// The boundary test admits a hyphen, so a hypothetical future hyphenated step (say
/// `check-foo`) would draw its prefix step's annotation; no such step exists today
/// (#530 reviewer note).
fn names_native_step(text: &str, step: &str) -> bool {
    let needle = format!("specsync change {step}");
    let mut from = 0;
    while let Some(at) = text[from..].find(&needle) {
        let end = from + at + needle.len();
        let boundary = match text[end..].chars().next() {
            None => true,
            Some(c) => !c.is_ascii_alphanumeric(),
        };
        let unwrapped = step == "ship" && text[end..].starts_with("-status");
        if boundary && !unwrapped {
            return true;
        }
        from = end;
    }
    false
}

/// The status read, within the native read bound.
fn status(root: &Path, arguments: &[String], rerun: &str) -> Result<i32> {
    let deadline = match native_deadline(std::env::var_os(NATIVE_TIMEOUT_VARIABLE).as_deref()) {
        Ok(deadline) => deadline,
        Err(got) => bail!(
            "{NATIVE_TIMEOUT_VARIABLE} must be a whole number of seconds from 1 to 3600; got {got:?}, so specsync was not run. Run `{NATIVE_TIMEOUT_VARIABLE}=120 {rerun}`."
        ),
    };
    let mut argv = vec![SPECSYNC.to_string()];
    argv.extend(arguments.iter().cloned());
    let limits = Limits {
        stdout_cap: usize::MAX,
        stderr_cap: usize::MAX,
        deadline,
    };
    let output = records::run_bounded(root, &argv, &[], &limits)
        .map_err(|error| not_started("status", &error))?;
    if output.timed_out {
        let longer = (deadline.as_secs() * 4).min(3_600);
        bail!(
            "specsync change status gave no response within {} s ({NATIVE_TIMEOUT_VARIABLE}) and was stopped; nothing was recorded. Run `{NATIVE_TIMEOUT_VARIABLE}={longer} {rerun}` to wait longer.",
            deadline.as_secs()
        );
    }
    let stdout = with_approval_basis(&output.stdout);
    pass_through(&stdout, &output.stderr)?;
    let code = exit_code(output.exit_code, output.signal);
    // #530: annotate on every exit; a refused status can carry the same raw handoffs.
    teach_wrapped(&stdout, &output.stderr);
    Ok(code)
}

/// A definition approval as `chough change status`, `chough next` and `chough change
/// ready` show it (#442): `relayed` when the claim carries `relayed_by`, otherwise
/// `direct`. `approved_by` is the claim's name. `relayed_by` is the recorder.
pub(super) struct ApprovalBasis {
    pub(super) basis: &'static str,
    pub(super) approved_by: String,
    pub(super) relayed_by: Option<String>,
}

impl ApprovalBasis {
    /// The readable form. A relayed approval is exactly
    /// `Approved by <name>, relayed by <recorder>`.
    pub(super) fn phrase(&self) -> String {
        match &self.relayed_by {
            Some(recorder) => {
                format!("Approved by {}, relayed by {recorder}", self.approved_by)
            }
            None => format!("Approved by {} (direct)", self.approved_by),
        }
    }
}

/// The definition approval in a SpecSync status document's `recorded_claims`, if it
/// names one. A review claim is not an approval.
pub(super) fn approval_basis(status: &serde_json::Value) -> Option<ApprovalBasis> {
    let claims = status.get("recorded_claims")?.as_array()?;
    let claim = claims.iter().find(|claim| {
        claim.get("gate").and_then(serde_json::Value::as_str) == Some("definition")
    })?;
    let approved_by = claim
        .get("name")
        .and_then(serde_json::Value::as_str)
        .filter(|name| !name.is_empty())?
        .to_string();
    match claim.get("relayed_by").filter(|value| value.is_object()) {
        Some(relay) => {
            let recorder = relay
                .get("recorded_by")
                .and_then(serde_json::Value::as_str)
                .filter(|name| !name.is_empty())?;
            Some(ApprovalBasis {
                basis: "relayed",
                approved_by,
                relayed_by: Some(recorder.to_string()),
            })
        }
        None => Some(ApprovalBasis {
            basis: "direct",
            approved_by,
            relayed_by: None,
        }),
    }
}

/// SpecSync's status JSON with `summary.approval_basis` and
/// `summary.approval_relayed_by` added when a definition claim is present (#442).
/// Every other byte stays as SpecSync wrote it: a refusal, a document with no
/// definition claim, and output that is not one JSON value pass through unchanged.
fn with_approval_basis(stdout: &[u8]) -> Vec<u8> {
    let Ok(text) = std::str::from_utf8(stdout) else {
        return stdout.to_vec();
    };
    let Ok(value) = serde_json::from_str::<serde_json::Value>(text) else {
        return stdout.to_vec();
    };
    if value
        .pointer("/summary/approval_basis")
        .and_then(serde_json::Value::as_str)
        .is_some()
    {
        return stdout.to_vec();
    }
    let Some(basis) = approval_basis(&value) else {
        return stdout.to_vec();
    };
    if !value
        .get("summary")
        .is_some_and(serde_json::Value::is_object)
    {
        return stdout.to_vec();
    }
    insert_summary_fields(text, &basis)
        .map(String::into_bytes)
        .unwrap_or_else(|| stdout.to_vec())
}

/// Insert the two summary fields before the summary object's closing brace, leaving
/// every other byte of `text` as it was.
fn insert_summary_fields(text: &str, basis: &ApprovalBasis) -> Option<String> {
    let span = summary_object_span(text)?;
    let object = &text[span.clone()];
    let body = &object[1..object.len() - 1];
    let pretty = body.contains('\n');
    let basis_json = serde_json::to_string(basis.basis).ok()?;
    let relay_json = match &basis.relayed_by {
        Some(name) => serde_json::to_string(name).ok()?,
        None => "null".to_string(),
    };
    let new_object = if body.trim().is_empty() {
        if pretty {
            format!(
                "{{\n  \"approval_basis\": {basis_json},\n  \"approval_relayed_by\": {relay_json}\n}}"
            )
        } else {
            format!("{{\"approval_basis\":{basis_json},\"approval_relayed_by\":{relay_json}}}")
        }
    } else if pretty {
        let brace_indent = text[..span.end]
            .rfind('\n')
            .map(|newline| {
                text[newline + 1..span.end - 1]
                    .chars()
                    .take_while(|character| *character == ' ')
                    .count()
            })
            .unwrap_or(0);
        let field_indent = " ".repeat(brace_indent + 2);
        let close_indent = " ".repeat(brace_indent);
        let kept = body.trim_end();
        format!(
            "{{{kept},\n{field_indent}\"approval_basis\": {basis_json},\n{field_indent}\"approval_relayed_by\": {relay_json}\n{close_indent}}}"
        )
    } else {
        format!(
            "{{{},\"approval_basis\":{basis_json},\"approval_relayed_by\":{relay_json}}}",
            body.trim()
        )
    };
    let mut updated = String::with_capacity(text.len() + new_object.len());
    updated.push_str(&text[..span.start]);
    updated.push_str(&new_object);
    updated.push_str(&text[span.end..]);
    Some(updated)
}

/// The byte range of the top-level `summary` object, including its braces.
fn summary_object_span(text: &str) -> Option<std::ops::Range<usize>> {
    let bytes = text.as_bytes();
    let mut index = 0;
    let mut depth = 0i32;
    while index < bytes.len() {
        match bytes[index] {
            b'"' => {
                let (end, value) = read_json_string(bytes, index)?;
                if depth == 1 && value == "summary" {
                    let mut cursor = end;
                    while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
                        cursor += 1;
                    }
                    if cursor < bytes.len() && bytes[cursor] == b':' {
                        cursor += 1;
                        while cursor < bytes.len() && bytes[cursor].is_ascii_whitespace() {
                            cursor += 1;
                        }
                        if cursor < bytes.len() && bytes[cursor] == b'{' {
                            let close = matching_brace(bytes, cursor)?;
                            return Some(cursor..close + 1);
                        }
                        return None;
                    }
                }
                index = end;
            }
            b'{' | b'[' => {
                depth += 1;
                index += 1;
            }
            b'}' | b']' => {
                depth -= 1;
                index += 1;
            }
            _ => index += 1,
        }
    }
    None
}

/// The index after a JSON string that starts at `open` (the opening quote), and the
/// unescaped contents. Enough to compare the key `summary`.
fn read_json_string(bytes: &[u8], open: usize) -> Option<(usize, String)> {
    let mut index = open + 1;
    let mut value = String::new();
    while index < bytes.len() {
        match bytes[index] {
            b'\\' => {
                index += 1;
                if index >= bytes.len() {
                    return None;
                }
                value.push(bytes[index] as char);
                index += 1;
            }
            b'"' => return Some((index + 1, value)),
            byte => {
                value.push(byte as char);
                index += 1;
            }
        }
    }
    None
}

/// The index of the `}` that closes the `{` at `open`.
fn matching_brace(bytes: &[u8], open: usize) -> Option<usize> {
    let mut depth = 0i32;
    let mut index = open;
    let mut in_string = false;
    let mut escape = false;
    while index < bytes.len() {
        let byte = bytes[index];
        if in_string {
            if escape {
                escape = false;
            } else if byte == b'\\' {
                escape = true;
            } else if byte == b'"' {
                in_string = false;
            }
            index += 1;
            continue;
        }
        match byte {
            b'"' => in_string = true,
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(index);
                }
            }
            _ => {}
        }
        index += 1;
    }
    None
}

/// `chough change ship` (REQ-cli-059): every check first, with nothing run or written;
/// then the ship; then the gate close and the move into done, each as Chough's own
/// command.
fn ship(root: &Path, args: ShipArgs) -> Result<i32> {
    let id = &args.id;
    // REQ-records-006 (#367): every message before the id is checked against the
    // session shows it only when it is clean.
    let id_shown = crate::leaks::shown("id", id);
    let relay_command = |gate: &str| {
        format!(
            "chough change ship {id_shown} --close-gate \"{gate}\" --decided-by \"<who>\" --words \"<their words>\" --where \"<where>\" --recorded-by \"<agent>\""
        )
    };
    // REQ-cli-059 (modified): --list and --gate name a listed gate, whose summary must
    // still have its listed digest, before anything runs.
    let listed = match (&args.list, args.gate) {
        (Some(list), Some(number)) => Some((
            list.clone(),
            crate::gates::check_listed(root, list, number)?,
        )),
        _ => None,
    };
    let close_gate = listed
        .as_ref()
        .map(|(_, listed)| listed.gate.clone())
        .or_else(|| args.close_gate.clone());
    let session = crate::checkpoint::read_session(root)?.to_value()?;
    match session["native_change"].as_str() {
        None => bail!(
            "refused:no-native-change: the active session records no native change, so nothing ran.\nRun `chough checkpoint --native-change {id_shown}`, then `chough change ship {id_shown}` again."
        ),
        Some(other) if other != id => bail!(
            "refused:other-change: the active session's native change is {other}, not {id_shown}, so nothing ran.\nRun `chough change ship {other}` to ship it, or `chough session use <key>` to make {id_shown}'s session active."
        ),
        Some(_) => {}
    }
    let stage = session["stage"]["current"].as_str().unwrap_or_default();
    if stage != "accept" {
        bail!(
            "refused:not-at-accept: ship runs at accept, and the active session is at {stage}, so nothing ran.\nRun `chough stage advance --to accept`, then `chough change ship {id_shown}` again."
        );
    }
    let open: Vec<String> = session["awaiting_human"]
        .as_array()
        .map(|gates| {
            gates
                .iter()
                .filter_map(|gate| gate.as_str().map(String::from))
                .collect()
        })
        .unwrap_or_default();
    let named = close_gate.as_deref();
    if let Some(other) = open.iter().find(|gate| Some(gate.as_str()) != named) {
        if named.is_some_and(|named| open.iter().any(|gate| gate == named)) {
            bail!(
                "refused:other-gates-open: ship closes only the gate it names, and gate \"{other}\" is open too, so nothing ran.\nDecide it first with `chough checkpoint --close-gate \"{other}\" --decided-by \"<who>\" --words \"<their words>\" --where \"<where>\" --recorded-by \"<agent>\"{}`, then run `chough change ship {id_shown}` with the review relay again.",
                other_gate_flags(root, other)
            );
        }
        bail!(
            "refused:gate-open: gate \"{other}\" is open, and ship closes it after shipping only with its relay, so nothing ran.\nRun `{}`.",
            relay_command(other)
        );
    }
    let values = [
        ("--decided-by", args.decided_by.as_deref()),
        ("--words", args.words.as_deref()),
        ("--where", args.place.as_deref()),
        ("--recorded-by", args.recorded_by.as_deref()),
    ];
    let mut relayed = crate::checkpoint::check_relay(root, &open, named, values).map_err(|problem| {
        use crate::checkpoint::RelayProblem;
        match problem {
            RelayProblem::WithoutGate(given) => anyhow::anyhow!(
                "refused:relay-without-gate: {} describe a human's decision at a gate, and no gate is open, so nothing ran.\nRun `chough change ship {id_shown}` without them.",
                given.join(", ")
            ),
            // The `--close-gate` text is named by what it holds (REQ-records-006, #412).
            RelayProblem::Incomplete(gate, missing) => {
                let gate = crate::leaks::shown("gate", &gate);
                anyhow::anyhow!(
                    "refused:relay-incomplete: closing gate \"{gate}\" after the ship needs who decided, their words, where they said them and the recording agent; {} {} missing or blank, so nothing ran.\nRun `{}`.",
                    missing.join(", "),
                    if missing.len() == 1 { "is" } else { "are" },
                    relay_command(&gate)
                )
            }
            RelayProblem::NotOpen(gate, _) => {
                let gate = crate::leaks::shown("gate", &gate);
                anyhow::anyhow!(
                    "refused:gate-not-open: no gate is open, so there is no gate \"{gate}\" to close, and nothing ran.\nRun `chough change ship {id_shown}` without --close-gate and the relay."
                )
            }
            RelayProblem::TooLong(gate, length) => {
                let gate = crate::leaks::shown("gate", &gate);
                anyhow::anyhow!(
                    "refused:relay-too-long: the decision for gate \"{gate}\" would be {length} bytes, over the {}-byte checkpoint text bound, so nothing ran.\nShorten --words or --where (keep the full text in a committed file and name it in --where), then run `{}`.",
                    crate::stage::RELAY_TEXT_LIMIT,
                    relay_command(&gate)
                )
            }
            RelayProblem::Identity(error) => error,
        }
    })?;

    // REQ-cli-059 (#298): refuse before anything runs when the change's history holds a
    // commit that SpecSync reads as corrupt, so nothing is left half done.
    refuse_corrupt_history(root, id)?;

    // REQ-cli-059, REQ-records-008: a gate that drives review ships with the decided
    // human's review, verdict pass since a ship runs only on acceptance, unless a
    // scoped review is already current. The identity is resolved before SpecSync runs,
    // and a refused review stops the ship.
    let mut native_ran = None;
    let mut reviewed: Option<(String, String)> = None;
    let mut decided_human: Option<crate::humans::Human> = None;
    if let Some((gate, relay, _)) = relayed.as_mut() {
        crate::checkpoint::guard_relay(relay)?;
        let checkpoint = crate::checkpoint::read_checkpoint_unlocked(root)?;
        let drives = crate::checkpoint::effective_drives(root, &checkpoint, gate)?;
        // REQ-records-008: every close names one configured human, whatever the gate
        // drives, before SpecSync runs.
        let human = crate::humans::resolve(root, &relay.decided_by)?;
        decided_human = Some(human.clone());
        // #388: `humans::run` refuses a person with no `specsync_actor` before SpecSync
        // runs, so a ship whose review is already current needs none.
        if drives != crate::humans::Drives::None {
            native_ran = Some(if drives != crate::humans::Drives::Review {
                format!(
                    "no native {} ran: change ship records only a review",
                    drives.name()
                )
            } else if review_is_current(root, id) {
                format!("the scoped review of {id} was already current, so no review ran")
            } else {
                let step = crate::humans::Step::Review {
                    verdict: "pass".into(),
                    relay: (&*relay).into(),
                };
                let ran = crate::humans::run(root, id, &human, &step)?;
                if ran.code != 0 {
                    pass_through(&ran.stdout, &ran.stderr)?;
                    return Ok(ran.code);
                }
                pass_through(&[], &ran.stdout)?;
                pass_through(&[], &ran.stderr)?;
                reviewed = Some((
                    format!("specsync change review {id}"),
                    human.specsync_actor.clone(),
                ));
                step.summary(id, &human)
            });
        }
    }

    // REQ-cli-060: a direct write before the ship stays pending for the move into done.
    let before = crate::direct_writes::before_step(root, id);
    let mut command = Command::new(SPECSYNC);
    command.args(["change", "ship", id]).current_dir(root);
    let output =
        records::run_owned(&mut command, None).map_err(|error| not_started("ship", &error))?;
    if let Some(before) = before {
        let _ = crate::direct_writes::after_step(root, before);
    }
    pass_through(&output.stdout, &output.stderr)?;
    let code = exit_code(output.status.code(), signal(&output.status));
    if code != 0 {
        return Ok(code);
    }

    // REQ-cli-059 (0.6.1): after SpecSync's output, a short text summary of the review,
    // the ship, the gate close and the move into done; each step's full report under
    // --json instead.
    let review = match (&relayed, &native_ran) {
        (None, _) => "none ran; no gate was named to close".to_string(),
        (Some((gate, _, _)), None) => format!("none ran; gate \"{gate}\" drives no native step"),
        (Some(_), Some(ran)) => ran.clone(),
    };
    let mut summary = vec![
        format!("Review: {review}"),
        format!("Ship: specsync change ship {id} succeeded; its output is above"),
    ];
    let gate_closed = match &relayed {
        Some((gate, relay, _)) => format!(
            "Gate: \"{gate}\" closed with {}'s decision, recorded by {} as a relayed claim",
            decided_human
                .as_ref()
                .map(|human| human.name.as_str())
                .unwrap_or(&relay.decided_by),
            relay.recorded_by
        ),
        None => "Gate: none was named, so none closed".to_string(),
    };
    if relayed.is_none() {
        summary.push(gate_closed.clone());
    }

    // After a successful ship: Chough's own commands, so their checks and records are
    // exactly those of `chough checkpoint --close-gate` and `chough stage advance`.
    let mut steps: Vec<(String, Vec<String>)> = vec![];
    if let Some((gate, relay, _)) = relayed {
        steps.push((
            format!(
                "chough checkpoint --close-gate \"{gate}\" --decided-by \"{}\" --words \"{}\" --where \"{}\" --recorded-by \"{}\"",
                relay.decided_by, relay.words, relay.place, relay.recorded_by
            ),
            vec![
                "checkpoint".into(),
                "--close-gate".into(),
                gate,
                "--decided-by".into(),
                relay.decided_by,
                "--words".into(),
                relay.words,
                "--where".into(),
                relay.place,
                "--recorded-by".into(),
                relay.recorded_by,
            ]
            .into_iter()
            .chain(listed.iter().flat_map(|(list, listed)| {
                [
                    "--summary-digest".to_string(),
                    listed.digest.clone(),
                    "--list".to_string(),
                    list.clone(),
                ]
            }))
            // The review, if any, ran before the ship; the close names it and runs none.
            .chain(
                native_ran
                    .iter()
                    .flat_map(|ran| ["--native-ran".to_string(), ran.clone()]),
            )
            .chain(reviewed.iter().flat_map(|(command, actor)| {
                [
                    "--native-command".to_string(),
                    command.clone(),
                    "--native-actor".to_string(),
                    actor.clone(),
                ]
            }))
            .collect(),
        ));
    }
    // The move prints its full report under --json, and its short text summary, which
    // ends this one, otherwise.
    let mut advance = ["stage", "advance", "--to", "done"]
        .map(String::from)
        .to_vec();
    if args.json {
        advance.push("--json".into());
    }
    steps.push(("chough stage advance --to done".into(), advance));
    let chough = std::env::current_exe()?;
    // REQ-cli-059 (#369): the gate close and the move into done act on the session this
    // command resolved, pinned or not, never on whatever the shared pointer says now.
    let session = crate::sessions::id_of(&crate::sessions::checkpoint_path(root)?);
    for (index, (shown, arguments)) in steps.iter().enumerate() {
        let mut command = Command::new(&chough);
        command.arg("--root").arg(root);
        if let Some(session) = &session {
            command.arg("--session").arg(session);
        }
        command.args(arguments).current_dir(root);
        let output = records::run_owned(&mut command, None)?;
        if !output.status.success() {
            if !args.json {
                print_summary(&summary)?;
            }
            pass_through(&output.stdout, &output.stderr)?;
            let remaining: Vec<&str> = steps[index..]
                .iter()
                .map(|(shown, _)| shown.as_str())
                .collect();
            bail!(
                "specsync change ship {id} succeeded, so the change is shipped; `{shown}` was refused. Run `{}`.",
                remaining.join("`, then `")
            );
        }
        if args.json {
            pass_through(&output.stdout, &output.stderr)?;
            continue;
        }
        pass_through(&[], &output.stderr)?;
        if index + 1 < steps.len() {
            summary.push(gate_closed.clone());
        } else {
            summary.extend(
                String::from_utf8_lossy(&output.stdout)
                    .lines()
                    .map(String::from),
            );
        }
    }
    if !args.json {
        print_summary(&summary)?;
    }
    Ok(0)
}

/// `chough change approve` (REQ-cli-071): every check first, with nothing run or
/// written; then the approval, whose output, refusals and exit code pass through
/// unchanged, so a relayed human approval of the change definition never needs a
/// direct `specsync change approve` call.
fn approve(root: &Path, args: ApproveArgs) -> Result<i32> {
    let ApproveArgs {
        id,
        actor,
        words,
        place,
        recorded_by,
        via,
        note,
    } = args;
    // REQ-cli-057 (G1, #367): an argument SpecSync would echo back is checked
    // before it runs.
    refuse_unshowable(&[("id", &id)])?;
    let id_shown = crate::leaks::shown("id", &id);
    // REQ-cli-071: an approval without the approver, their words or the citation
    // is not a relay, so a missing or blank relay field refuses before anything
    // runs, as ship's incomplete relay does.
    let mut missing: Vec<&str> = ["--actor", "--words", "--where"]
        .iter()
        .zip([
            actor.as_deref().unwrap_or_default(),
            words.as_deref().unwrap_or_default(),
            place.as_deref().unwrap_or_default(),
        ])
        .filter(|(_, value)| value.trim().is_empty())
        .map(|(name, _)| *name)
        .collect();
    if recorded_by
        .as_deref()
        .is_some_and(|value| value.trim().is_empty())
    {
        missing.push("--recorded-by");
    }
    if via.as_deref().is_some_and(|value| value.trim().is_empty()) {
        missing.push("--via");
    }
    if !missing.is_empty() {
        bail!(
            "refused:incomplete-relay: the relay for {id_shown} needs who decided, their words, where they said them and the recording agent; {} {} missing or blank, so nothing ran.\nRun `chough change approve {id_shown} --actor \"<name>\" --words \"<their words>\" --where \"<citation>\" [--recorded-by \"<agent>\"].",
            missing.join(", "),
            if missing.len() == 1 { "is" } else { "are" }
        );
    }
    // REQ-cli-071: without --recorded-by, the note names the running binary.
    let recorded_by =
        recorded_by.unwrap_or_else(|| format!("chough {}", env!("CARGO_PKG_VERSION")));
    // REQ-cli-071 (#412): SpecSync writes the actor and the note into the change's
    // approval record, so they are checked as any written value is, before it runs.
    let mut actor = actor.unwrap_or_default();
    let words = words.unwrap_or_default();
    let place = place.unwrap_or_default();
    let spoken_actor = actor.clone();
    let mut redacted = guard_text("actor", &mut actor)?;
    let relayed = via.as_deref().unwrap_or("yes");
    let mut note = relay_note(
        relayed,
        &actor,
        &words,
        &place,
        &recorded_by,
        note.as_deref(),
    );
    redacted += guard_text("note", &mut note)?;
    say_redacted(redacted);
    // #475: one identity rule for both. A relay names a configured human as every gate
    // close does, and the native approval runs as that human's SpecSync actor; an
    // unknown or ambiguous actor value refuses before anything runs. An actor that
    // --redact replaced is no longer a name, so nothing resolves for it and the
    // redacted relay runs as before.
    let native_actor = if actor == spoken_actor {
        crate::humans::resolve(root, &actor)?
            .native_actor()?
            .to_string()
    } else {
        actor.clone()
    };
    // REQ-cli-060: a direct write before the approval stays pending for the next
    // stage move.
    let before = crate::direct_writes::before_step(root, &id);
    let mut command = Command::new(SPECSYNC);
    command
        .args([
            "change",
            "approve",
            &id,
            "--actor",
            &native_actor,
            "--note",
            &note,
        ])
        .current_dir(root);
    let output =
        records::run_owned(&mut command, None).map_err(|error| not_started("approve", &error))?;
    if let Some(before) = before {
        let _ = crate::direct_writes::after_step(root, before);
    }
    pass_through(&output.stdout, &output.stderr)?;
    let code = exit_code(output.status.code(), signal(&output.status));
    if code == 0 {
        say_lag(root, &id);
    }
    Ok(code)
}

/// `chough change send-back` (REQ-cli-095, #511): every check first, with nothing run
/// or written; then the send-back, whose output, refusals and exit code pass through
/// unchanged, so re-scoping an approved change follows the same relay path as approval
/// and never needs a direct `specsync change send-back` call.
fn send_back(root: &Path, args: SendBackArgs) -> Result<i32> {
    let SendBackArgs {
        id,
        actor,
        reason,
        words,
        place,
        recorded_by,
        via,
        note,
    } = args;
    // REQ-cli-057 (G1, #367): an argument SpecSync would echo back is checked
    // before it runs.
    refuse_unshowable(&[("id", &id)])?;
    let id_shown = crate::leaks::shown("id", &id);
    // REQ-cli-095: a send-back without the human, their words, the citation or the
    // reason is not a relay, so a missing or blank relay field refuses before
    // anything runs, as approve's incomplete relay does.
    let mut missing: Vec<&str> = ["--actor", "--words", "--where", "--reason"]
        .iter()
        .zip([
            actor.as_deref().unwrap_or_default(),
            words.as_deref().unwrap_or_default(),
            place.as_deref().unwrap_or_default(),
            reason.as_deref().unwrap_or_default(),
        ])
        .filter(|(_, value)| value.trim().is_empty())
        .map(|(name, _)| *name)
        .collect();
    if recorded_by
        .as_deref()
        .is_some_and(|value| value.trim().is_empty())
    {
        missing.push("--recorded-by");
    }
    if via.as_deref().is_some_and(|value| value.trim().is_empty()) {
        missing.push("--via");
    }
    if !missing.is_empty() {
        bail!(
            "refused:incomplete-relay: the relay for {id_shown} needs who decided, their words, where they said them, the reason the scope is wrong and the recording agent; {} {} missing or blank, so nothing ran.\nRun `chough change send-back {id_shown} --actor \"<name>\" --words \"<their words>\" --where \"<citation>\" --reason \"<why the scope is wrong>\" [--recorded-by \"<agent>\"].",
            missing.join(", "),
            if missing.len() == 1 { "is" } else { "are" }
        );
    }
    // REQ-cli-095: without --recorded-by, the reason names the running binary.
    let recorded_by =
        recorded_by.unwrap_or_else(|| format!("chough {}", env!("CARGO_PKG_VERSION")));
    // REQ-cli-095 (#412): SpecSync writes the actor and the reason into the change's
    // send-back record, so they are checked as any written value is, before it runs.
    let mut actor = actor.unwrap_or_default();
    let words = words.unwrap_or_default();
    let place = place.unwrap_or_default();
    let reason = reason.unwrap_or_default();
    let spoken_actor = actor.clone();
    let mut redacted = guard_text("actor", &mut actor)?;
    let relayed = via.as_deref().unwrap_or("yes");
    let mut composed = send_back_reason(
        &reason,
        relayed,
        &actor,
        &words,
        &place,
        &recorded_by,
        note.as_deref(),
    );
    redacted += guard_text("reason", &mut composed)?;
    say_redacted(redacted);
    // #475: one identity rule for both. A relay names a configured human as every gate
    // close does, and the native send-back runs as that human's SpecSync actor; an
    // unknown or ambiguous actor value refuses before anything runs. An actor that
    // --redact replaced is no longer a name, so nothing resolves for it and the
    // redacted relay runs as before.
    let native_actor = if actor == spoken_actor {
        crate::humans::resolve(root, &actor)?
            .native_actor()?
            .to_string()
    } else {
        actor.clone()
    };
    // REQ-cli-060: a direct write before the send-back stays pending for the next
    // stage move.
    let before = crate::direct_writes::before_step(root, &id);
    let mut command = Command::new(SPECSYNC);
    command
        .args([
            "change",
            "send-back",
            &id,
            "--actor",
            &native_actor,
            "--reason",
            &composed,
        ])
        .current_dir(root);
    let output =
        records::run_owned(&mut command, None).map_err(|error| not_started("send-back", &error))?;
    if let Some(before) = before {
        let _ = crate::direct_writes::after_step(root, before);
    }
    pass_through(&output.stdout, &output.stderr)?;
    Ok(exit_code(output.status.code(), signal(&output.status)))
}

/// REQ-cli-081 (#506): after `approve` or `check` succeeds, one stderr note when the
/// session's stage lags behind the native change. Stdout stays SpecSync's bytes.
fn say_lag(root: &Path, change: &str) {
    if let Some(note) = crate::drift::after_native_step(root, change) {
        eprintln!("Stage lag: {note}");
    }
}

/// The note a relayed approval carries (REQ-cli-071): the relay's fields, in one
/// note, in order, so SpecSync's approval record keeps who decided, their words,
/// the citation and the recording agent together.
fn relay_note(
    via: &str,
    actor: &str,
    words: &str,
    place: &str,
    recorded_by: &str,
    note: Option<&str>,
) -> String {
    let mut fields = vec![
        format!("relayed={via}"),
        format!("decided-by={actor}"),
        format!("words={words}"),
        format!("where={place}"),
        format!("recorded-by={recorded_by}"),
    ];
    if let Some(note) = note.filter(|note| !note.is_empty()) {
        fields.push(format!("note={note}"));
    }
    fields.join("; ")
}

/// The reason a relayed send-back carries (REQ-cli-095): the human's reason first,
/// then [`relay_note`]'s fields in the same order and joining, so SpecSync's
/// send-back record keeps why the approved scope is wrong, who decided, their words,
/// the citation and the recording agent together in one grammar.
fn send_back_reason(
    reason: &str,
    via: &str,
    actor: &str,
    words: &str,
    place: &str,
    recorded_by: &str,
    note: Option<&str>,
) -> String {
    format!(
        "reason={reason}; {}",
        relay_note(via, actor, words, place, recorded_by, note)
    )
}

/// The short summary's text, at most [`SUMMARY_LINES`] lines (REQ-cli-059). When
/// the summary is longer, its last line names how many lines were dropped and
/// points at `--json`, which prints every step's full report, so an agent loses
/// nothing.
fn short_summary(lines: &[String]) -> String {
    let mut lines = lines.to_vec();
    if lines.len() > SUMMARY_LINES {
        // The cut's marker is the last line, so a cut keeps the first SUMMARY_LINES - 1
        // lines and names the full report under --json rather than dropping silently.
        let kept = SUMMARY_LINES - 1;
        let dropped = lines.len() - kept;
        lines.truncate(kept);
        lines.push(format!(
            "… {dropped} more lines; run with --json for the full report"
        ));
    }
    lines.join("\n")
}

/// Print the short summary (REQ-cli-059).
fn print_summary(lines: &[String]) -> Result<()> {
    let mut stdout = crate::records::Quiet(io::stdout().lock());
    for line in short_summary(lines).lines() {
        writeln!(stdout, "{line}")?;
    }
    stdout.flush()?;
    Ok(())
}

/// The flags closing `gate` needs beyond the relay: a gate that drives review takes
/// the human's verdict, or `--no-native` for a decision that is not a review
/// (REQ-records-008).
fn other_gate_flags(root: &Path, gate: &str) -> &'static str {
    let drives = crate::checkpoint::read_checkpoint_unlocked(root)
        .and_then(|session| crate::checkpoint::effective_drives(root, &session, gate));
    match drives {
        Ok(crate::humans::Drives::Review) => {
            " --verdict <pass|block> (or --no-native for a decision that is not a review)"
        }
        _ => "",
    }
}

/// Whether SpecSync reports a current scoped review for `id`; an unreadable status
/// counts as not current, so the review runs and SpecSync decides.
fn review_is_current(root: &Path, id: &str) -> bool {
    records::native_json(root, "specsync", &["change", "status", id, "--json"])
        .value
        .is_some_and(|value| {
            value.pointer("/summary/scoped_review_current") == Some(&serde_json::Value::Bool(true))
        })
}

/// The native read bound: 120 s unless the variable names a whole number of seconds
/// from 1 to 3600, as for Chough's other native reads; anything else is refused with
/// the value it got.
fn native_deadline(value: Option<&OsStr>) -> Result<Duration, String> {
    let Some(value) = value else {
        return Ok(NATIVE_DEADLINE);
    };
    value
        .to_str()
        .and_then(|text| text.parse::<u64>().ok())
        .filter(|seconds| (1..=3_600).contains(seconds))
        .map(Duration::from_secs)
        .ok_or_else(|| value.to_string_lossy().chars().take(64).collect::<String>())
}

/// Copy SpecSync's bytes to Chough's own streams, unchanged.
fn pass_through(stdout: &[u8], stderr: &[u8]) -> Result<()> {
    let mut out = crate::records::Quiet(io::stdout().lock());
    out.write_all(stdout)?;
    out.flush()?;
    let mut err = crate::records::Quiet(io::stderr().lock());
    err.write_all(stderr)?;
    err.flush()?;
    Ok(())
}

/// SpecSync's exit code; a SpecSync ended by a signal ends Chough with 128 plus that
/// signal, as a shell reports it.
fn exit_code(code: Option<i32>, signal: Option<i32>) -> i32 {
    code.unwrap_or_else(|| 128 + signal.unwrap_or(0))
}

#[cfg(unix)]
fn signal(status: &std::process::ExitStatus) -> Option<i32> {
    use std::os::unix::process::ExitStatusExt;
    status.signal()
}

#[cfg(not(unix))]
fn signal(_: &std::process::ExitStatus) -> Option<i32> {
    None
}

// ---------------------------------------------------------------------------
// Audit-finding attribution (REQ-cli-086, #531)
// ---------------------------------------------------------------------------

/// An open SpecSync change, read from its local workspace file — no native read.
/// `paths` are the declared paths a path-coverage finding is matched against.
pub(super) struct OpenChange {
    pub id: String,
    pub paths: Vec<String>,
}

/// The open changes from `.specsync/changes/*/state.json`, ordered by id. An
/// unreadable workspace is skipped: attribution never fails a command.
pub(super) fn open_changes(root: &Path) -> Vec<OpenChange> {
    let dir = root.join(".specsync").join("changes");
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return vec![];
    };
    let mut changes = vec![];
    for entry in entries.flatten() {
        let Ok(text) = std::fs::read_to_string(entry.path().join("state.json")) else {
            continue;
        };
        let Ok(value) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        let Some(id) = value.get("id").and_then(serde_json::Value::as_str) else {
            continue;
        };
        let paths = value
            .get("affected_paths")
            .and_then(serde_json::Value::as_array)
            .map_or_else(Vec::new, |paths| {
                paths
                    .iter()
                    .filter_map(serde_json::Value::as_str)
                    .map(str::to_string)
                    .collect()
            });
        changes.push(OpenChange {
            id: id.to_string(),
            paths,
        });
    }
    changes.sort_by(|left, right| left.id.cmp(&right.id));
    changes
}

/// Whose an audit finding is (REQ-cli-086).
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Owner {
    /// The session's native change.
    Yours,
    /// Another open change, by id.
    Other(String),
    /// No open change claims it; never guess.
    Unattributed,
}

/// One reported audit finding, with the open change it belongs to.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Attribution {
    /// The finding's original line, unchanged.
    pub line: String,
    /// `error` or `warning`, as SpecSync reports it.
    pub severity: String,
    /// Whose the finding is, from the change id it names.
    pub owner: Owner,
    /// For a path-coverage finding, each listed path with its owner.
    pub paths: Vec<(String, Owner)>,
}

/// The path-coverage finding's fixed lead in SpecSync's audit text.
const PATH_COVERAGE: &str = "meaningful changed paths are not covered by an active change:";

/// Classify each `error:`/`warning:` line of audit output by the open change it
/// belongs to. A line that names no open change stays unattributed; nothing here
/// rewrites SpecSync's text (DRIVE-20).
pub(super) fn attribute_lines(
    lines: &[String],
    session_change: Option<&str>,
    open: &[OpenChange],
) -> Vec<Attribution> {
    let mut out = vec![];
    for line in lines {
        let line = line.trim_end();
        let (severity, rest) = if let Some(rest) = line.strip_prefix("error: ") {
            ("error", rest)
        } else if let Some(rest) = line.strip_prefix("warning: ") {
            ("warning", rest)
        } else {
            continue;
        };
        if let Some(listed) = rest.strip_prefix(PATH_COVERAGE) {
            let paths = listed
                .split(',')
                .map(str::trim)
                .filter(|path| !path.is_empty())
                .map(|path| (path.to_string(), owner_of_path(path, session_change, open)))
                .collect();
            out.push(Attribution {
                line: line.to_string(),
                severity: severity.to_string(),
                owner: Owner::Unattributed,
                paths,
            });
            continue;
        }
        // `error: <change-id>: <message>` — the id before the second colon.
        let owner = rest
            .split_once(": ")
            .map_or(Owner::Unattributed, |(head, _)| {
                owner_of_id(head, session_change, open)
            });
        out.push(Attribution {
            line: line.to_string(),
            severity: severity.to_string(),
            owner,
            paths: vec![],
        });
    }
    out
}

fn owner_of_id(id: &str, session_change: Option<&str>, open: &[OpenChange]) -> Owner {
    if Some(id) == session_change {
        return Owner::Yours;
    }
    if open.iter().any(|change| change.id == id) {
        return Owner::Other(id.to_string());
    }
    Owner::Unattributed
}

fn owner_of_path(path: &str, session_change: Option<&str>, open: &[OpenChange]) -> Owner {
    for change in open {
        if change.paths.iter().any(|declared| declared == path) {
            return if Some(change.id.as_str()) == session_change {
                Owner::Yours
            } else {
                Owner::Other(change.id.clone())
            };
        }
    }
    Owner::Unattributed
}

/// The chough wrapper for the first raw `specsync change ...` command a finding
/// names, or None when it names none. CLI-4: the guidance names the wrapper, not
/// the raw command.
fn wrapper_command(line: &str) -> Option<String> {
    let start = line.find("`specsync change ")? + 1;
    let rest = &line[start..];
    let end = rest.find('`')?;
    let command = &rest[..end];
    Some(format!("chough{}", &command["specsync".len()..]))
}

/// The attribution block: each finding with the open change it belongs to, a
/// `not yours` marker for a finding of a change other than the session's, and
/// the next command. Empty when no other change is open or the audit is clean
/// (REQ-cli-086).
pub(super) fn attribution_lines(
    session_change: Option<&str>,
    others: &[String],
    findings: &[Attribution],
) -> Vec<String> {
    if others.is_empty() || findings.is_empty() {
        return vec![];
    }
    let mut out = vec![format!(
        "audit attribution (session change: {}; other open changes: {}):",
        session_change.unwrap_or("none"),
        others.join(", ")
    )];
    for finding in findings {
        match &finding.owner {
            Owner::Other(id) => out.push(format!(
                "  {} [{}] not yours — {id} is another open change; wait for its owner or ask them; do not edit it from this session",
                finding.severity, id
            )),
            Owner::Yours => {
                let mut line = format!(
                    "  {} [{}] yours — this session's change; fix it here",
                    finding.severity,
                    session_change.unwrap_or("the session's change")
                );
                if let Some(wrapper) = wrapper_command(&finding.line) {
                    line.push_str(&format!("; run `{wrapper}`"));
                }
                out.push(line);
            }
            Owner::Unattributed => out.push(format!(
                "  {} [unattributed] no open change names this finding; ask which change owns it instead of guessing",
                finding.severity
            )),
        }
        for (path, owner) in &finding.paths {
            match owner {
                Owner::Other(id) => {
                    out.push(format!("    {path}: [{id}] not yours — declared by {id}"))
                }
                Owner::Yours => out.push(format!(
                    "    {path}: yours — declared by this session's change"
                )),
                Owner::Unattributed => out.push(format!(
                    "    {path}: unattributed — no open change declares it"
                )),
            }
        }
    }
    out
}

/// The audit's findings with their owners, for the surfaces that report them.
pub(super) struct AuditReport {
    /// The session's native change, when it has one.
    pub session_change: Option<String>,
    /// The open changes other than the session's native change, by id.
    pub others: Vec<String>,
    /// The attributed findings; empty for a clean audit.
    pub findings: Vec<Attribution>,
    /// The rendered attribution block; empty when there is nothing to attribute.
    pub lines: Vec<String>,
}

/// Run `specsync change audit` and return its stdout, stderr and exit code.
fn run_audit_native(root: &Path) -> Result<(Vec<u8>, Vec<u8>, i32)> {
    let mut command = Command::new(SPECSYNC);
    command.args(["change", "audit"]).current_dir(root);
    let output =
        records::run_owned(&mut command, None).map_err(|error| not_started("audit", &error))?;
    let code = exit_code(output.status.code(), signal(&output.status));
    Ok((output.stdout, output.stderr, code))
}

/// #531 (REQ-cli-086): the attribution report for the tree, or None when no
/// change other than the session's native change is open — then no extra native
/// read happens (DRIVE-2, DRIVE-15). The audit runs once and its findings are
/// classified by [`attribute_lines`].
pub(super) fn audit_report(
    root: &Path,
    session_change: Option<&str>,
) -> Result<Option<AuditReport>> {
    let open = open_changes(root);
    let others: Vec<String> = open
        .iter()
        .filter(|change| Some(change.id.as_str()) != session_change)
        .map(|change| change.id.clone())
        .collect();
    if others.is_empty() {
        return Ok(None);
    }
    let (stdout, stderr, _) = run_audit_native(root)?;
    let findings = attribute_output(&stdout, &stderr, session_change, &open);
    let lines = attribution_lines(session_change, &others, &findings);
    Ok(Some(AuditReport {
        session_change: session_change.map(str::to_string),
        others,
        findings,
        lines,
    }))
}

/// Classify the findings in both of SpecSync's streams. Findings go to stderr,
/// but a line SpecSync prints elsewhere with the same shape is still a finding.
fn attribute_output(
    stdout: &[u8],
    stderr: &[u8],
    session_change: Option<&str>,
    open: &[OpenChange],
) -> Vec<Attribution> {
    let mut lines = vec![];
    for stream in [stdout, stderr] {
        lines.extend(String::from_utf8_lossy(stream).lines().map(str::to_string));
    }
    attribute_lines(&lines, session_change, open)
}

/// The active session's native change, when a session exists and records one.
fn active_native_change(root: &Path) -> Option<String> {
    crate::checkpoint::read_session(root)
        .ok()
        .and_then(|session| session.to_value().ok())
        .and_then(|value| value["native_change"].as_str().map(str::to_string))
}

/// #531 (REQ-cli-086): `chough change audit`. Runs SpecSync's audit, passes its
/// stdout, stderr and exit code through unchanged (DRIVE-20), and appends the
/// attribution block when another change is open on the base and the audit has
/// findings. Read-only: no baseline, no record, no gate.
fn audit(root: &Path) -> Result<i32> {
    let session_change = active_native_change(root);
    let (stdout, stderr, code) = run_audit_native(root)?;
    pass_through(&stdout, &stderr)?;
    let open = open_changes(root);
    let others: Vec<String> = open
        .iter()
        .filter(|change| Some(change.id.as_str()) != session_change.as_deref())
        .map(|change| change.id.clone())
        .collect();
    if !others.is_empty() {
        let findings = attribute_output(&stdout, &stderr, session_change.as_deref(), &open);
        for line in attribution_lines(session_change.as_deref(), &others, &findings) {
            let mut out = crate::records::Quiet(io::stdout().lock());
            let _ = writeln!(out, "{line}");
        }
    }
    Ok(code)
}

/// Refuse a ship whose change history SpecSync would read as corrupt (REQ-cli-059, #298):
/// a commit between the change's recorded base commit and HEAD that holds this change
/// itself both open, `.specsync/changes/<id>/state.json`, and archived,
/// `.specsync/archive/changes/<date>-<id>/state.json`; a leftover file other than
/// `state.json` is not a second state, as SpecSync reads it. SpecSync then reports the
/// archive's terminal evidence as `corrupt-history`, but only after it has archived, so
/// the ship would stop halfway. Another change kept both ways, as a stacked branch's merge
/// of main after a squash merge leaves, decides only its own evidence since SpecSync
/// 6.4.2 (CorvidLabs/spec-sync#1104), so it is not checked (#411).
///
/// Interim: this repeats one SpecSync rule in Chough until SpecSync offers a validity
/// preflight before the review (CorvidLabs/spec-sync#1082); then Chough calls that
/// instead. With no recorded base commit, or outside Git, there is nothing to check.
fn refuse_corrupt_history(root: &Path, id: &str) -> Result<()> {
    let state = root.join(".specsync/changes").join(id).join("state.json");
    let Some(base) = std::fs::read_to_string(state)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok())
        .and_then(|state| state["base_commit"].as_str().map(String::from))
        .filter(|base| !base.is_empty())
    else {
        return Ok(());
    };
    let git = |arguments: &[&str]| -> Option<String> {
        let output = records::run_owned(
            Command::new("git").arg("-C").arg(root).args(arguments),
            None,
        )
        .ok()?;
        output
            .status
            .success()
            .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
    };
    // Outside a Git repository there is nothing to check.
    if git(&["rev-parse", "--git-dir"]).is_none() {
        return Ok(());
    }
    // A base_commit that is not a Git object id (a hand edit, a bad merge of
    // state.json) names no range at all, as a base that is gone does: say so without
    // showing the value, and go on, as before this check existed. Only then is it
    // ASCII, so the short form below is a safe byte slice.
    if base.is_empty() || base.len() > 64 || !base.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        eprintln!(
            "note: the change's recorded base commit is not a Git object id, so its history from that base could not be checked; the ship goes on."
        );
        return Ok(());
    }
    let short_base = &base[..base.len().min(12)];
    // The remote to fetch from, by its real name so the command pastes as printed: the
    // one the current branch tracks, else the only remote there is (the tester's
    // recheck of #413).
    let tracked = git(&["symbolic-ref", "--quiet", "--short", "HEAD"])
        .and_then(|branch| git(&["config", &format!("branch.{}.remote", branch.trim())]))
        .map(|remote| remote.trim().to_string())
        .filter(|remote| !remote.is_empty() && remote != ".");
    let remotes: Vec<String> = git(&["remote"])
        .map(|names| {
            names
                .lines()
                .filter(|name| !name.is_empty())
                .map(String::from)
                .collect()
        })
        .unwrap_or_default();
    let remote = tracked.or_else(|| (remotes.len() == 1).then(|| remotes[0].clone()));
    let refetch = match &remote {
        // A name that cannot be shown is not printed, so there is nothing to paste.
        Some(remote) if crate::leaks::unshowable(remote).is_some() => format!(
            "Run `git fetch --refetch -- <remote>` with the name of {}, to fetch every object again, then the ship.",
            crate::leaks::shown("remote", remote)
        ),
        // One quoted word after `--`, so any name a person's config holds pastes as one
        // argument and is never read as an option or by the shell.
        Some(remote) => format!(
            "Run `git fetch --refetch -- {}` to fetch every object again, then the ship.",
            shell_quoted(remote)
        ),
        // Several remotes and none tracked: they exist, so name a few to choose from.
        None if !remotes.is_empty() => {
            let mut named: Vec<String> = remotes
                .iter()
                .take(5)
                .map(|remote| match crate::leaks::unshowable(remote) {
                    Some(_) => crate::leaks::shown("remote", remote),
                    None => shell_quoted(remote),
                })
                .collect();
            if remotes.len() > 5 {
                named.push(format!("{} more (`git remote`)", remotes.len() - 5));
            }
            format!(
                "Run `git fetch --refetch -- <remote>` with the remote that holds this history, one of {}, to fetch every object again, then the ship.",
                named.join(", ")
            )
        }
        None => "Add the remote that holds this history with `git remote add <name> <url>`, then run `git fetch --refetch -- <name>` to fetch every object again, then the ship.".to_string(),
    };
    let unchecked = |what: &str| {
        anyhow::anyhow!(
            "refused:history-unchecked: Git could not read {what}, so this change's history from its base commit {short_base} to HEAD could not be checked and nothing ran.\n{refetch}"
        )
    };
    // REQ-cli-059 (#400): a base commit that is not an object. In a shallow clone the
    // history is only missing here, so fetching it is the way on; in a complete clone,
    // as after a squash merge removed the base, there is no range to read at all, and
    // refusing would stop the ship for good, so it goes on and says so.
    if git(&["cat-file", "-e", &format!("{base}^{{commit}}")]).is_none() {
        if git(&["rev-parse", "--is-shallow-repository"])
            .as_deref()
            .map(str::trim)
            == Some("true")
        {
            bail!(
                "refused:history-unchecked: this shallow clone does not hold the change's base commit {short_base}, so its history to HEAD could not be checked and nothing ran.\nRun `git fetch --unshallow`, then the ship again."
            );
        }
        eprintln!(
            "note: the change's base commit {short_base} is not in this repository, as after a squash merge removed it, so its history from that base could not be checked; the ship goes on."
        );
        return Ok(());
    }
    // REQ-cli-059 (#400): the whole range, however many commits.
    let range = format!("{base}..HEAD");
    // When a commit object itself cannot be read, `git rev-list` says which on
    // standard error (`error: Could not read <id>`); name that commit, else the range.
    let listed = records::run_owned(
        Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["rev-list", &range]),
        None,
    )
    .map_err(|_| unchecked(&range))?;
    if !listed.status.success() {
        let said = String::from_utf8_lossy(&listed.stderr);
        let lost = said
            .split(|character: char| !character.is_ascii_hexdigit())
            .find(|word| word.len() == 40 || word.len() == 64);
        return Err(match lost {
            Some(lost) => unchecked(&format!("commit {lost}")),
            None => unchecked(&range),
        });
    }
    let commits = String::from_utf8_lossy(&listed.stdout).into_owned();
    // One streaming call gives each commit's two folder trees and its root tree, so
    // commits that leave both folders as they were cost no further Git call.
    // `./` names each folder from the project, which may be in a subdirectory of its
    // repository (REQ-cli-093).
    let mut asked = String::new();
    for commit in commits.lines() {
        asked.push_str(&format!(
            "{commit}:./.specsync/changes\n{commit}:./.specsync/archive/changes\n{commit}^{{tree}}\n"
        ));
    }
    let trees = records::run_owned(
        Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["cat-file", "--batch-check"]),
        Some(asked.as_bytes()),
    )
    .ok()
    .filter(|output| output.status.success())
    .map(|output| String::from_utf8_lossy(&output.stdout).into_owned())
    .ok_or_else(|| unchecked("the trees of the commits in that range"))?;
    // A present folder answers `<tree id> tree <size>`; a missing one
    // `<commit>:<path> missing`, which is one value here, "missing", whatever the commit.
    let tree_ids: Vec<&str> = trees
        .lines()
        .map(|line| {
            if line.ends_with(" missing") {
                "missing"
            } else {
                line.split_whitespace().next().unwrap_or_default()
            }
        })
        .collect();
    // Fewer answers than questions would leave commits unread; never pass them.
    if tree_ids.len() != commits.lines().count() * 3 {
        return Err(unchecked("the trees of every commit in that range"));
    }
    let mut by_trees: std::collections::HashMap<(String, String), bool> =
        std::collections::HashMap::new();
    // `missing` is also Git's answer for a folder that exists but whose own tree cannot
    // be read (corvid-agent's review of #413). `git ls-tree -d` reads only the parent
    // trees, so it still lists such a folder; one listing per distinct root tree.
    let mut folders_by_root: std::collections::HashMap<String, String> =
        std::collections::HashMap::new();
    // Newest first, as `git rev-list` gives them: every commit in the window that holds
    // this change both ways, so the refusal can name the one that brought it in, as
    // SpecSync's own reason does, and say how many hold it.
    let mut holding: Vec<String> = Vec::new();
    for (index, commit) in commits.lines().enumerate() {
        let key = (
            tree_ids[index * 3].to_string(),
            tree_ids[index * 3 + 1].to_string(),
        );
        if key.0 == "missing" || key.1 == "missing" {
            let root_tree = tree_ids[index * 3 + 2];
            if root_tree == "missing" {
                return Err(unchecked(&format!("commit {commit}")));
            }
            let folders = match folders_by_root.get(root_tree) {
                Some(folders) => folders.clone(),
                None => {
                    let folders = git(&[
                        "ls-tree",
                        "-d",
                        "--name-only",
                        commit,
                        "--",
                        ".specsync/changes",
                        ".specsync/archive/changes",
                    ])
                    .ok_or_else(|| unchecked(&format!("commit {commit}")))?;
                    folders_by_root.insert(root_tree.to_string(), folders.clone());
                    folders
                }
            };
            let exists = |path: &str| folders.lines().any(|line| line == path);
            if (key.0 == "missing" && exists(".specsync/changes"))
                || (key.1 == "missing" && exists(".specsync/archive/changes"))
            {
                return Err(unchecked(&format!("commit {commit}")));
            }
        }
        let both = match by_trees.get(&key) {
            // With either folder absent no change can be both open and archived.
            _ if key.0 == "missing" || key.1 == "missing" => false,
            Some(both) => *both,
            None => {
                let both = holds_both_ways(&git, commit, id)
                    .ok_or_else(|| unchecked(&format!("commit {commit}")))?;
                by_trees.insert(key, both);
                both
            }
        };
        if both {
            holding.push(commit.to_string());
        }
    }
    if !holding.is_empty() {
        let both = id;
        let short = |commit: &str| commit[..commit.len().min(12)].to_string();
        let first = short(holding.last().map(String::as_str).unwrap_or_default());
        let (held, those) = match holding.len() {
            1 => (
                "it is the only commit that holds it".to_string(),
                "that commit",
            ),
            count => (
                format!("{count} commits from it to {} hold it", short(&holding[0])),
                "those commits",
            ),
        };
        bail!(
            "refused:corrupt-history: commit {first} in this change's history brought in change `{both}` both open (.specsync/changes/{both}/state.json) and archived (under .specsync/archive/changes/), and {held}; SpecSync reads that as corrupt history, so the archive's terminal evidence would not authenticate and the ship would stop halfway; nothing ran. Rebuild the branch from the default branch without {those} (for example, start a new branch from it and bring over this change's own commits), then run `chough change check {id}` and the ship again. (Chough checks this until SpecSync's own preflight, CorvidLabs/spec-sync#1082, exists.)"
        );
    }
    Ok(())
}

/// `value` as one POSIX shell word: in single quotes, each `'` written as `'\''`.
fn shell_quoted(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

/// Whether `commit` holds the change `id` itself both open and archived, by its
/// `state.json` on each side, as SpecSync counts it (#298, #333); None when Git cannot
/// list that commit's tree. Another change kept both ways no longer matters: since
/// SpecSync 6.4.2 its broken history decides only its own terminal evidence
/// (CorvidLabs/spec-sync#1104, #411).
fn holds_both_ways(
    git: &dyn Fn(&[&str]) -> Option<String>,
    commit: &str,
    id: &str,
) -> Option<bool> {
    let paths = git(&[
        "ls-tree",
        "-r",
        "--name-only",
        commit,
        "--",
        ".specsync/changes",
        ".specsync/archive/changes",
    ])?;
    // SpecSync's rule counts a change's `state.json` on both sides, not any file: a
    // leftover such as a `tasks.md` beside an archive is not a second state (#333).
    let mut open = false;
    let mut archived = false;
    for path in paths.lines() {
        let Some(folder) = path.strip_suffix("/state.json") else {
            continue;
        };
        if let Some(folder) = folder.strip_prefix(".specsync/archive/changes/") {
            // `<YYYY-MM-DD>-<id>`: the change ID follows the 11-byte date prefix.
            if !folder.contains('/')
                && folder.len() > 11
                && folder.as_bytes()[10] == b'-'
                && &folder[11..] == id
            {
                archived = true;
            }
        } else if folder.strip_prefix(".specsync/changes/") == Some(id) {
            open = true;
        }
    }
    Some(open && archived)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_native_bound_accepts_one_to_3600_seconds_and_defaults_to_120() {
        assert_eq!(native_deadline(None), Ok(NATIVE_DEADLINE));
        assert_eq!(
            native_deadline(Some(OsStr::new("1"))),
            Ok(Duration::from_secs(1))
        );
        assert_eq!(
            native_deadline(Some(OsStr::new("3600"))),
            Ok(Duration::from_secs(3_600))
        );
        for invalid in ["0", "3601", "-1", "1.5", "", "soon"] {
            assert!(
                native_deadline(Some(OsStr::new(invalid))).is_err(),
                "{invalid}"
            );
        }
    }

    /// REQ-cli-059 (#276): a summary longer than [`SUMMARY_LINES`] is cut, and its
    /// last line names the dropped lines and `--json` for the full report.
    #[test]
    fn the_summary_names_the_cut_and_json_when_it_is_longer_than_twelve_lines() {
        let lines: Vec<String> = (1..=20).map(|n| format!("line {n}")).collect();
        let summary = short_summary(&lines);
        let printed: Vec<&str> = summary.lines().collect();
        assert_eq!(printed.len(), SUMMARY_LINES, "{summary}");
        assert_eq!(
            printed[SUMMARY_LINES - 1],
            "… 9 more lines; run with --json for the full report"
        );
        assert!(printed[SUMMARY_LINES - 1].contains("--json"));
        assert_eq!(
            printed[..SUMMARY_LINES - 1],
            lines[..SUMMARY_LINES - 1]
                .iter()
                .map(|line| line.as_str())
                .collect::<Vec<_>>()
        );
        // At the bound and under it, every line is printed whole and in order.
        let short: Vec<String> = (1..=SUMMARY_LINES).map(|n| format!("line {n}")).collect();
        assert_eq!(short_summary(&short), short.join("\n"));
    }

    #[test]
    fn a_retry_names_the_status_change_only_when_one_was_given() {
        let with = ["change", "status", "free-shipping", "--json"].map(String::from);
        let without = ["change", "status", "--json"].map(String::from);
        assert_eq!(rerun("status", &with), "chough change status free-shipping");
        assert_eq!(rerun("status", &without), "chough change status");
        assert_eq!(rerun("check", &with), "chough change check");
    }

    #[test]
    fn affected_paths_notice_reports_replacement_and_missing_paths() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("src/lib.rs"), "").unwrap();

        // Replacing existing declared paths emits a clear count note.
        std::fs::create_dir_all(root.join(".specsync/changes/demo")).unwrap();
        std::fs::write(
            root.join(".specsync/changes/demo/state.json"),
            r#"{"affected_paths":["src/a.rs","src/b.rs"]}"#,
        )
        .unwrap();
        let args = ["change", "answer", "demo", "affected_paths", "src/lib.rs"].map(String::from);
        let ctx = affected_paths_context(root, "answer", &args).unwrap();
        assert_eq!(ctx.previous_count, 2);
        assert_eq!(
            affected_paths_notice(root, &ctx).as_deref(),
            Some("chough: replaced 2 declared affected_paths with 1 path(s)")
        );

        // No previously declared paths + nonexistent probe path warns.
        std::fs::write(
            root.join(".specsync/changes/demo/state.json"),
            r#"{"affected_paths":[]}"#,
        )
        .unwrap();
        let probe = ["change", "answer", "demo", "affected_paths", "x"].map(String::from);
        let ctx = affected_paths_context(root, "answer", &probe).unwrap();
        assert_eq!(ctx.previous_count, 0);
        let warning = affected_paths_notice(root, &ctx).unwrap();
        assert!(warning.contains("warning:"), "{warning}");
        assert!(warning.contains("exist on disk"), "{warning}");

        // No previously declared paths + existing path emits nothing.
        let valid = ["change", "answer", "demo", "affected_paths", "src/lib.rs"].map(String::from);
        let ctx = affected_paths_context(root, "answer", &valid).unwrap();
        assert_eq!(affected_paths_notice(root, &ctx), None);

        // Other questions produce no context.
        let other = ["change", "answer", "demo", "constraints", "none"].map(String::from);
        assert!(affected_paths_context(root, "answer", &other).is_none());
    }

    /// #526: the status parser reads plain, untracked and rename entries of a
    /// `--porcelain=v1 -z --untracked-files=all` listing.
    #[test]
    fn uncommitted_files_parses_porcelain_z_entries() {
        let status = " M README.md\0?? scratch.txt\0R  src/new.rs\0src/old.rs\0";
        assert_eq!(
            uncommitted_files(status),
            vec![
                ("README.md".to_string(), false),
                ("scratch.txt".to_string(), true),
                ("src/new.rs".to_string(), false),
                ("src/old.rs".to_string(), false),
            ]
        );
        // An empty tree lists nothing, and a trailing empty field is skipped.
        assert!(uncommitted_files("").is_empty());
        assert_eq!(
            uncommitted_files(" M a.md\0"),
            vec![("a.md".to_string(), false)]
        );
    }

    /// #526: the change's own files are allowed; anything else is not.
    #[test]
    fn uncommitted_allowed_covers_the_change_s_own_files() {
        let declared = vec!["src/ci.rs".to_string(), "tests/".to_string()];
        let specs = vec!["cli".to_string(), "my-module".to_string()];
        let allowed = |path: &str| uncommitted_allowed(path, "fix-526", &declared, &specs);
        // Declared paths, as a file and as a whole declared folder.
        assert!(allowed("src/ci.rs"));
        assert!(allowed("tests/new_test.rs"));
        // Chough's own records and the change's own SpecSync workspace.
        assert!(allowed(".chough/sessions/2026-12-19-fix-526/session.md"));
        assert!(allowed(".chough/cases/cli.demo.cases.toml"));
        assert!(allowed(".specsync/changes/fix-526/state.json"));
        assert!(allowed(".specsync/changes/fix-526/deltas/cli.md"));
        // The specs the change materializes, with either spelling of a hyphenated module.
        assert!(allowed("specs/cli/requirements.md"));
        assert!(allowed("specs/cli/history/fix-526.md"));
        assert!(allowed("specs/my_module/requirements.md"));
        // Another change's workspace, unrelated files and near-name prefixes are not.
        assert!(!allowed(".specsync/changes/other-change/state.json"));
        assert!(!allowed("README.md"));
        assert!(!allowed("src/ci.rs.bak"));
        assert!(!allowed("tests-extra/x.rs"));
        assert!(!allowed("specs/records/requirements.md"));
        assert!(!allowed(".choughold/x"));
    }

    /// #528: the restore note names what went back, points at SpecSync's
    /// error for the cause, and mirrors the command the agent ran.
    #[test]
    fn a_restore_note_names_the_cause_source_and_the_command_to_run_again() {
        let with_commit = ["change", "check", "demo-1", "--commit"].map(String::from);
        let restore = Restore {
            reverted: vec![
                ".specsync/changes/demo-1/state.json".to_string(),
                "specs/cli/requirements.md".to_string(),
            ],
            warnings: vec![],
        };
        let note = restore_note(&with_commit, &restore);
        assert!(note.contains("restored the tree and the index"), "{note}");
        assert!(note.contains("2 path(s) reverted"), "{note}");
        assert!(
            note.contains("chough change check demo-1."),
            "the default check command is named: {note}"
        );
        let no_commit = ["change", "check", "demo-1"].map(String::from);
        assert!(
            restore_note(&no_commit, &restore).contains("chough change check demo-1 --no-commit."),
            "a --no-commit run is named the same way"
        );
        let warned = Restore {
            reverted: vec![],
            warnings: vec!["the index could not be restored".to_string()],
        };
        let note = restore_note(&with_commit, &warned);
        assert!(note.contains("could not finish restoring"), "{note}");
        assert!(note.contains("git status"), "{note}");
    }

    /// #528 review: the unprotected note names the problem and the command
    /// to run again, so a refusal inside Git is never silent.
    #[test]
    fn an_unprotected_note_says_why_the_refusal_could_not_be_restored() {
        let arguments = ["change", "check", "demo-1", "--commit"].map(String::from);
        let note = unprotected_note(
            &arguments,
            "git status listed a path that is not valid UTF-8",
        );
        assert!(note.contains("passes through unprotected"), "{note}");
        assert!(note.contains("not valid UTF-8"), "{note}");
        assert!(
            note.contains("chough change check demo-1` again."),
            "the default check command is named: {note}"
        );
        let plain = ["change", "check", "demo-1"].map(String::from);
        assert!(
            unprotected_note(&plain, "x")
                .contains("chough change check demo-1 --no-commit` again."),
            "a --no-commit run is named the same way"
        );
    }

    // REQ-cli-086 (#531): the attribution parser over SpecSync's real audit text.

    #[test]
    fn attribute_lines_classifies_the_issue_531_findings() {
        let open = vec![
            OpenChange {
                id: "mine".into(),
                paths: vec!["src/ci.rs".into()],
            },
            OpenChange {
                id: "other-work".into(),
                paths: vec![],
            },
        ];
        let lines = vec![
            "Auditing active changes (2)…".to_string(),
            "error: other-work: at least one acceptance criterion is required; run `specsync change answer other-work acceptance_criteria ...`".to_string(),
            "error: meaningful changed paths are not covered by an active change: specs/cli/requirements.md, src/ci.rs".to_string(),
            // The continuation line is SpecSync's real output, split across two
            // literals so the CLI-4 scanner in tests/optional.rs reads this test
            // data as test data, not as a recommendation; the runtime string is
            // the whole line.
            "  cover them: specsync change "
                .to_string()
                + "new \"<summary>\" --kind bug-fix --spec <module> --path src/ci.rs",
        ];
        let found = attribute_lines(&lines, Some("mine"), &open);
        assert_eq!(found.len(), 2, "only error:/warning: lines are findings");
        assert_eq!(found[0].owner, Owner::Other("other-work".into()));
        assert_eq!(found[0].severity, "error");
        assert_eq!(found[1].paths.len(), 2);
        assert_eq!(
            found[1].paths[0],
            ("specs/cli/requirements.md".to_string(), Owner::Unattributed)
        );
        assert_eq!(found[1].paths[1], ("src/ci.rs".to_string(), Owner::Yours));
    }

    #[test]
    fn attribute_lines_marks_the_session_change_as_yours_and_keeps_old_input_working() {
        let open = vec![OpenChange {
            id: "fix-531".into(),
            paths: vec![],
        }];
        let lines = vec![
            "error: fix-531: at least one acceptance criterion is required".to_string(),
            "warning: fix-531: a warning is still a finding".to_string(),
        ];
        let found = attribute_lines(&lines, Some("fix-531"), &open);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].owner, Owner::Yours);
        assert_eq!(found[1].owner, Owner::Yours);
        assert_eq!(found[1].severity, "warning");
        // A clean audit and a single finding with no other change: no lines, no panic.
        assert!(attribute_lines(&[], Some("fix-531"), &open).is_empty());
        assert!(
            attribute_lines(
                &["✓ audit passed (1 active)".to_string()],
                Some("fix-531"),
                &open
            )
            .is_empty()
        );
    }

    #[test]
    fn attribute_lines_never_guesses_an_unknown_owner() {
        let lines = vec![
            "error: somebody-else: a change not open here".to_string(),
            "error: broken config line".to_string(),
        ];
        let found = attribute_lines(&lines, None, &[]);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].owner, Owner::Unattributed);
        assert_eq!(found[1].owner, Owner::Unattributed);
        assert_eq!(found[0].line, lines[0], "the original line stays unchanged");
    }

    #[test]
    fn attribution_lines_name_the_wrapper_and_stay_empty_without_another_change() {
        let open = vec![
            OpenChange {
                id: "mine".into(),
                paths: vec!["src/mine.rs".into()],
            },
            OpenChange {
                id: "other".into(),
                paths: vec!["src/theirs.rs".into()],
            },
        ];
        let lines = vec![
            "error: other: at least one acceptance criterion is required; run `specsync change answer other acceptance_criteria \"<observable outcome>\"`".to_string(),
            "error: mine: at least one acceptance criterion is required; run `specsync change answer mine acceptance_criteria \"<observable outcome>\"`".to_string(),
        ];
        let found = attribute_lines(&lines, Some("mine"), &open);
        let others = vec!["other".to_string()];
        let rendered = attribution_lines(Some("mine"), &others, &found);
        assert!(
            rendered[0].starts_with(
                "audit attribution (session change: mine; other open changes: other):"
            )
        );
        assert!(rendered.iter().any(|line| {
            line.contains("[other] not yours") && line.contains("wait for its owner or ask")
        }));
        assert!(rendered.iter().any(|line| {
            line.contains("[mine] yours")
                && line.contains("chough change answer mine acceptance_criteria")
        }));
        // No other change open: no attribution lines at all.
        assert!(attribution_lines(Some("mine"), &[], &found).is_empty());
        // Another change open but a clean audit: no lines either.
        assert!(attribution_lines(Some("mine"), &others, &[]).is_empty());
    }

    #[test]
    fn wrapper_command_rewrites_the_raw_specsync_command_and_names_none_without_one() {
        assert_eq!(
            wrapper_command(
                "error: mine: run `specsync change answer mine acceptance_criteria \"x\"` here"
            ),
            Some("chough change answer mine acceptance_criteria \"x\"".to_string())
        );
        assert_eq!(wrapper_command("error: mine: no command named"), None);
    }
}
