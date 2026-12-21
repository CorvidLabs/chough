// #383: a closed standard output or error ends no command. These shadow std's printing
// macros for every module below, which they precede: a write to a pipe whose reader has
// gone is taken as written, so the command finishes and exits with its own code, never
// 101; any other write error still panics, as std's macros do.
macro_rules! print {
    ($($arg:tt)*) => { crate::records::print_quietly(false, false, format_args!($($arg)*)) };
}
macro_rules! println {
    () => { crate::records::print_quietly(false, true, format_args!("")) };
    ($($arg:tt)*) => { crate::records::print_quietly(false, true, format_args!($($arg)*)) };
}
macro_rules! eprint {
    ($($arg:tt)*) => { crate::records::print_quietly(true, false, format_args!($($arg)*)) };
}
macro_rules! eprintln {
    () => { crate::records::print_quietly(true, true, format_args!("")) };
    ($($arg:tt)*) => { crate::records::print_quietly(true, true, format_args!($($arg)*)) };
}

mod actor;
mod attest;
mod bugs;
mod cases;
mod change;
mod checkpoint;
mod ci;
mod context;
mod direct_writes;
mod doctor;
mod drift;
mod evidence;
mod evidence_migrate;
mod gates;
mod history;
mod humans;
mod identity;
mod journal;
mod leaks;
mod library;
mod local; // step 4: machine-local state (wired here until the step 3 owner merges)
mod markdown;
mod migrate;
mod native;
mod native_check;
mod policy;
mod prefs;
mod ready;
mod records;
mod session_md;
mod sessions;
mod skill;
mod stage;
mod timing;
mod validate;
mod vault;

use anyhow::{Context, Result, bail, ensure};
use checkpoint::{Session, read_session};
use clap::{CommandFactory, Parser, Subcommand};
use records::valid_module_name;
use records::{NativeJson, local_path, native_json, print_json, write_new};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(
    version,
    about = "Checkpointed stages, focused context and honest evidence; native tools own lifecycle state"
)]
struct Cli {
    /// The project directory to work in.
    #[arg(long, global = true, default_value = ".")]
    root: PathBuf,
    /// Store `<redacted:<kind>>` in place of a local path, user or host name, email or
    /// credential in a committed record, instead of refusing the write (REQ-records-006).
    #[arg(long, global = true)]
    redact: bool,
    /// The session this command reads and writes, by ID, alias or bare slug, whatever the
    /// shared active-session pointer says; `CHOUGH_SESSION` sets it for a whole shell. The
    /// pointer never moves (REQ-cli-037). `init` and `inbox add` keep their own --session.
    #[arg(long, global = true)]
    session: Option<String>,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Install the workflow skill and `.chough/README.md`, and with --objective open the first
    /// session, without overwriting existing files.
    Init {
        /// The first session's objective; without it no session is created.
        #[arg(long)]
        objective: Option<String>,
        /// The first session's key; the objective's slug when omitted.
        #[arg(long = "session")]
        session: Option<String>,
        #[arg(long, default_value = "")]
        intent_scope: String,
        /// A module the first session covers; repeat the flag for each one.
        #[arg(long = "module")]
        modules: Vec<String>,
        /// Agent host whose project skill directory receives the bundle (repeatable).
        #[arg(long = "host", value_parser = skill::host_names())]
        hosts: Vec<String>,
    },
    /// Assemble bounded, deterministic session context from native sources.
    Context {
        /// Print the context as JSON instead of Markdown.
        #[arg(long)]
        json: bool,
    },
    /// The full report, always printed as JSON: checkpoint, observations and native
    /// SpecSync status, without claiming approval.
    Status {
        /// Show only observations recorded in this environment, for example `local`.
        #[arg(long)]
        environment: Option<String>,
        /// Accepted for compatibility; status always prints JSON.
        #[arg(long)]
        json: bool,
    },
    /// The focused next action within 16384 bytes, from one native status read,
    /// plus one audit read when another change is open on the base; text by
    /// default. `chough status` is the full view.
    Next {
        /// Show only observations recorded in this environment, for example `local`.
        #[arg(long)]
        environment: Option<String>,
        /// Print the same fields as compact JSON (schema_version 1, view next).
        #[arg(long)]
        json: bool,
    },
    /// Preview the migration of a 0.5.x project's records to 0.6.0, or apply a
    /// previewed plan by its digest with the human's consent (REQ-records-009).
    Migrate(migrate::MigrateArgs),
    /// Show or update the canonical checkpoint.
    Checkpoint(Box<checkpoint::CheckpointArgs>),
    /// Route between stages within native lifecycle gates.
    Stage {
        /// Print a move's full JSON report instead of its short text summary
        /// (REQ-cli-008); `stage show` prints JSON either way.
        #[arg(long, global = true)]
        json: bool,
        #[command(subcommand)]
        command: stage::StageCommand,
    },
    /// Correct an earlier Timeline entry by appending a correction linked to it; history
    /// is never rewritten (REQ-history-015).
    Correct(history::CorrectArgs),
    /// The active session's Timeline (REQ-history-002).
    History {
        #[command(subcommand)]
        command: history::HistoryCommand,
    },
    /// Validate, select and run test-case definitions.
    Cases {
        #[command(subcommand)]
        command: cases::CasesCommand,
    },
    /// Record an observation; never executes a test or authenticates an actor.
    Evidence {
        #[command(subcommand)]
        command: evidence::EvidenceCommand,
    },
    /// Keep the local bug backlog.
    Bug {
        #[command(subcommand)]
        command: bugs::BugCommand,
    },
    /// Standing project preferences, each with its source.
    Pref {
        #[command(subcommand)]
        command: prefs::PrefCommand,
    },
    /// Run-only consent for the current objective.
    Consent {
        #[command(subcommand)]
        command: prefs::ConsentCommand,
    },
    /// Optional repeated validation of one case.
    Validate {
        #[command(subcommand)]
        command: validate::ValidateCommand,
    },
    /// Optional project-local librarian.
    Library {
        #[command(subcommand)]
        command: library::LibraryCommand,
    },
    /// The knowledge journal: short dated posts that link the records (REQ-records-011).
    Journal {
        #[command(subcommand)]
        command: journal::JournalCommand,
    },
    /// Report how long stages, tests, bug fixes and human gates took, from existing
    /// records; read-only, and every duration is elapsed wall-clock time, not effort.
    Timing(Box<timing::TimingArgs>),
    /// Inspect or update installed copies of the workflow skill.
    Skill {
        #[command(subcommand)]
        command: skill::SkillCommand,
    },
    /// Sessions per objective or native change: new, use, list, close, finish, shelve.
    Session {
        #[command(subcommand)]
        command: sessions::SessionCommand,
    },
    /// Create-only inbox entries for subagents, folded into the active session.
    Inbox {
        #[command(subcommand)]
        command: sessions::InboxCommand,
    },
    /// Run SpecSync's change new, answer, check (with --commit) and status steps and pass
    /// their output, refusals and exit code through unchanged (REQ-cli-057).
    /// `approve` records a relayed human approval of the change definition, with the
    /// relay's fields in SpecSync's note (REQ-cli-071).
    /// `ready` lists everything still missing before approval and writes nothing
    /// (REQ-cli-067). `ship` checks first, runs `specsync change ship <id>`, then
    /// closes the review gate with its relay and moves the session to done
    /// (REQ-cli-059).
    Change {
        #[command(subcommand)]
        command: change::ChangeCommand,
    },
    /// Number every open human gate with a one-screen summary and its digest, and record
    /// one relayed reply for listed gates only (REQ-cli-061).
    Gate {
        #[command(subcommand)]
        command: gates::GateCommand,
    },
    /// Algorand Ed25519 keypairs, delegated human approvals (`corvid-cap/v1`), and
    /// tamper-checked commit attestations in `refs/notes/attest` (REQ-cli-091).
    Attest {
        #[command(subcommand)]
        command: attest::AttestCommand,
    },
    /// Find the Chough debt that stops a fresh worktree from entering Chough; `--fix`
    /// fixes it, and decision fixes also need `--reason` (DRIVE-17).
    Doctor(Box<doctor::DoctorArgs>),
    /// Reusable CI process gates (`check` verifies session, SpecSync change, and HI
    /// criterion coverage on code/config diffs, REQ-cli-082).
    Ci {
        #[command(subcommand)]
        command: ci::CiCommand,
    },
}

/// The command line, parsed. A usage error is printed as the argument parser words it,
/// except that a value it quotes that holds a leak or a control character is named by
/// what it holds, never shown (REQ-records-006, #367); help and version print as they do.
fn parse_cli() -> Cli {
    match Cli::try_parse() {
        Ok(cli) => cli,
        Err(error) if !error.use_stderr() => error.exit(),
        Err(error) => {
            eprint!("{}", usage_error_text(&error));
            std::process::exit(error.exit_code());
        }
    }
}

/// A usage error as Chough prints it (REQ-records-006, #367): the parser's words, with a
/// value it quotes that holds a leak or a control character replaced whole by what it
/// holds, and anything else that would leak or act on the terminal masked.
fn usage_error_text(error: &clap::Error) -> String {
    use clap::error::{ContextKind, ContextValue};
    let mut text = error.render().to_string();
    for kind in [
        ContextKind::InvalidValue,
        ContextKind::InvalidArg,
        ContextKind::InvalidSubcommand,
    ] {
        if let Some(ContextValue::String(value)) = error.get(kind)
            && let Some(held) = leaks::unshowable(value)
        {
            text = text.replace(value.as_str(), &format!("<value holding {held}>"));
        }
    }
    leaks::masked(&text)
}

/// Run Chough; an error is printed as Rust prints one, with each control character it
/// holds escaped, so no terminal acts on text an error quotes (REQ-records-016, #366).
fn main() -> std::process::ExitCode {
    match run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {}", leaks::printable(&format!("{error:?}"), false));
            std::process::ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    // A stop then finds orphans of what Chough started (#81, Linux; no effect elsewhere).
    records::become_subreaper();
    // `chough help --help` prints the top-level help and exits 0: clap's autogenerated help
    // subcommand takes its own `--help` off, so answer that invocation before parsing.
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    // #399: the global options may come first (`--root <dir>`, `--root=<dir>`,
    // `--redact`, `--session <id>`, `--session=<id>`).
    let mut args = args.as_slice();
    loop {
        // Raw bytes, so a `--root=` or `--session=` value that is not UTF-8 is skipped too.
        match args.first().map(|arg| arg.as_encoded_bytes()) {
            Some(b"--redact") => args = &args[1..],
            Some(b"--root" | b"--session") if args.len() > 1 => args = &args[2..],
            Some(arg) if arg.starts_with(b"--root=") || arg.starts_with(b"--session=") => {
                args = &args[1..]
            }
            _ => break,
        }
    }
    if args
        .first()
        .is_some_and(|arg| arg.as_os_str() == std::ffi::OsStr::new("help"))
        && args.get(1).is_some_and(|arg| {
            arg.as_os_str() == std::ffi::OsStr::new("--help")
                || arg.as_os_str() == std::ffi::OsStr::new("-h")
        })
    {
        let mut cmd = crate::Cli::command();
        cmd.build();
        let text = cmd.render_help().to_string();
        print!("{text}");
        return Ok(());
    }
    let mut cli = parse_cli();
    leaks::set_redacting(cli.redact);
    let root = cli.root.canonicalize().context("project root must exist")?;
    ensure!(root.is_dir(), "project root must be a directory");
    // REQ-records-010: one guard before any record is read or written. Clap has already
    // answered --help and --version.
    // `pref set|unset migration` writes no committed file but `.chough/preferences.json`, which the
    // migration keeps byte for byte, so the standing consent route of REQ-records-009
    // works before the first migration.
    let migration_preference = matches!(
        &cli.command,
        Commands::Pref {
            command: prefs::PrefCommand::Set { key, .. } | prefs::PrefCommand::Unset { key, .. },
        } if key == "migration"
    );
    if migration_preference
        || matches!(
            cli.command,
            Commands::Migrate(_)
                | Commands::Doctor(_)
                | Commands::Skill { .. }
                | Commands::Attest { .. }
        )
    {
        migrate::exempt_from_guard();
    } else {
        migrate::ensure_migrated(&root)?;
    }
    // REQ-cli-069: a command that only reads still runs while `.chough/` is
    // mid-conflict, though it takes the writer lock to read.
    if match &cli.command {
        Commands::Context { .. } => true,
        Commands::Stage {
            command: stage::StageCommand::Show,
            ..
        } => true,
        Commands::Checkpoint(args) => args.only_shows(),
        Commands::Ci { .. } => true,
        _ => false,
    } {
        checkpoint::reads_only();
    }
    // REQ-cli-037 (#271): a shell pins its session with --session or CHOUGH_SESSION, so
    // each agent writes to its own session whatever the shared pointer says. The commands
    // that set or name a session themselves are left alone.
    let requested = cli
        .session
        .clone()
        .map(|name| (name, "--session"))
        .or_else(|| {
            std::env::var("CHOUGH_SESSION")
                .ok()
                .filter(|value| !value.trim().is_empty())
                .map(|name| (name, "CHOUGH_SESSION"))
        });
    if let Some((name, source)) = &requested
        && !matches!(
            &cli.command,
            Commands::Init { .. }
                | Commands::Session { .. }
                | Commands::Migrate(_)
                | Commands::Skill { .. }
                | Commands::Doctor(_)
                | Commands::Attest { .. }
                | Commands::Ci { .. }
                | Commands::Inbox {
                    command: sessions::InboxCommand::Add { .. }
                }
        )
    {
        pin_session(&root, name, source)?;
    }
    // REQ-cli-080: doctor's session may also be an archived story, whose unfinished
    // folder it finishes; the name scopes the session sweep, and an open session is
    // still pinned (REQ-cli-037).
    if let Some((name, source)) = &requested
        && let Commands::Doctor(args) = &mut cli.command
    {
        args.scope = Some(doctor_scope(&root, name, source)?);
    }
    match cli.command {
        Commands::Init {
            objective,
            session,
            intent_scope,
            modules,
            hosts,
        } => init(&root, objective, session, intent_scope, modules, hosts)?,
        Commands::Context { json: as_json } => {
            let mut session = read_session(&root)?;
            // REQ-cli-012: the session's bugs include those filed in it.
            let Session::V2(held) = &mut session;
            held.bugs = bugs::of_session(&root, held);
            let sections = context::context(&root, &session, as_json)?;
            if as_json {
                let mut session_value = session.to_value()?;
                // REQ-cli-007 (#353): the session's pull request, when it has one.
                let Session::V2(checkpoint) = &session;
                if !checkpoint.meta.pr.is_empty() {
                    session_value["pr"] = json!(checkpoint.meta.pr);
                }
                print_json(
                    &json!({"schema_version": 1, "session": session_value, "sections": sections}),
                )?;
            } else {
                // F10d: the Markdown packet gives the session as Markdown; `--json`
                // keeps the session object.
                let mut packet = format!(
                    "# Chough context\n\n## Session\n\n{}",
                    context::session_markdown(&session)
                );
                for section in sections {
                    packet.push_str(&format!(
                        "\n## {} [{}]\n\n{}\n",
                        section.source, section.state, section.content
                    ));
                }
                // REQ-records-016 (#366): text from the records and the files it reads is
                // printed with each control character escaped.
                print!("{}", leaks::printable(&packet, false));
            }
        }
        Commands::Status { environment, .. } => {
            // REQ-cli-069: while `.chough/` is mid-conflict, the records are not read.
            if let Some(git) = doctor::git_operation(&root).filter(|git| git.blocks_writes()) {
                print_summary_first(&json!({
                    "schema_version": 1,
                    "summary": merge_in_progress(&git),
                }))?;
                return Ok(());
            }
            let report = status(&root, environment.as_deref())?;
            let phase = std::time::Instant::now();
            print_summary_first(&report)?;
            records::trace_phase("status.render", phase);
        }
        Commands::Next {
            environment,
            json: as_json,
        } => {
            // REQ-cli-021, REQ-history-006: no open session is the normal state after
            // the move into done, so next says so and exits 0; status still refuses.
            // REQ-cli-069: while `.chough/` is mid-conflict, the records are not read.
            if let Some(git) = doctor::git_operation(&root).filter(|git| git.blocks_writes()) {
                let view = merge_in_progress(&git);
                if as_json {
                    println!("{view}");
                } else {
                    print!(
                        "Git: {}\nNext: {}\n  Why: {}\n  Run: {}\n",
                        view["git_operation"]["text"].as_str().unwrap_or_default(),
                        view["next_valid_action"]["action"]
                            .as_str()
                            .unwrap_or_default(),
                        view["next_valid_action"]["reason"]
                            .as_str()
                            .unwrap_or_default(),
                        view["next_valid_action"]["command"]
                            .as_str()
                            .unwrap_or_default(),
                    );
                }
            } else if sessions::none_open(&root)? {
                print!("{}", no_open_session(&root, as_json));
            } else {
                print!("{}", next(&root, environment.as_deref(), as_json)?);
            }
        }
        Commands::Migrate(args) => migrate::run(&root, args)?,
        Commands::Checkpoint(args) => checkpoint::checkpoint_command(&root, *args)?,
        Commands::Stage { json, command } => stage::run(&root, command, json)?,
        Commands::History { command } => history::run(&root, command)?,
        Commands::Correct(args) => history::correct(&root, args)?,
        Commands::Cases { command } => {
            if let Some(code) = cases::run(&root, command)? {
                std::process::exit(code);
            }
        }
        Commands::Evidence { command } => evidence::run(&root, command)?,
        Commands::Bug { command } => bugs::run(&root, command)?,
        Commands::Pref { command } => prefs::pref(&root, command)?,
        Commands::Consent { command } => prefs::consent(&root, command)?,
        Commands::Validate { command } => validate::run(&root, command)?,
        Commands::Library { command } => library::run(&root, command)?,
        Commands::Journal { command } => journal::run(&root, command)?,
        Commands::Timing(args) => timing::run(&root, *args)?,
        Commands::Skill { command } => skill::run(&root, command)?,
        Commands::Session { command } => {
            let sets_pointer = matches!(
                command,
                sessions::SessionCommand::New { .. } | sessions::SessionCommand::Use { .. }
            );
            sessions::run(&root, command)?;
            // REQ-cli-037 (#372): these two set the pointer and ignore the pin, so say
            // when the pin still names another open session that later commands use.
            if sets_pointer
                && let Some((name, source)) = &requested
                && let Ok(pinned) = sessions::resolve_open(&root, name)
                && sessions::pointed(&root).ok().flatten().as_deref() != Some(pinned.as_str())
            {
                eprintln!(
                    "note: {source} still names session {pinned}; commands given it keep using that session, not the one made active"
                );
            }
        }
        Commands::Inbox { command } => sessions::inbox(&root, command)?,
        Commands::Change { command } => {
            let code = change::run(&root, command)?;
            if code != 0 {
                std::process::exit(code);
            }
        }
        Commands::Gate { command } => gates::run(&root, command)?,
        Commands::Attest { command } => attest::run(&root, command)?,
        Commands::Doctor(args) => {
            if doctor::run(&root, *args)? {
                std::process::exit(1);
            }
        }
        Commands::Ci { command } => {
            if ci::run(&root, command)? {
                std::process::exit(1);
            }
        }
    }
    Ok(())
}

/// `chough init --objective` while a session is open (REQ-cli-001).
const OPEN_SESSION_REFUSAL: &str =
    "the project already has an open session; run `chough session new <key>` for new work";

fn init(
    root: &Path,
    objective: Option<String>,
    session_key: Option<String>,
    intent_scope: String,
    modules: Vec<String>,
    hosts: Vec<String>,
) -> Result<()> {
    ensure!(
        modules.iter().all(|module| valid_module_name(module)),
        "invalid module name: use a module ID SpecSync accepts, such as cli or chat.service"
    );
    let hosts = if hosts.is_empty() {
        vec!["openai".to_string()]
    } else {
        hosts
    };
    let files = skill::planned_files(&hosts)?;
    for (name, _) in &files {
        local_path(root, name)?;
    }
    let mut created = vec![];
    let mut preserved = vec![];
    // REQ-cli (0.6.0): `--objective` creates the first session as `chough session new`
    // would, keyed by `--session` or the objective's slug; without it, none.
    if let Some(objective) = objective {
        ensure!(!objective.trim().is_empty(), "objective must not be blank");
        ensure!(
            sessions::open_ids(root)?.is_empty(),
            "{OPEN_SESSION_REFUSAL}"
        );
        let key = session_key.unwrap_or_else(|| identity::slug(&objective, "session", 64));
        // REQ-cli-001 (#386): the open-session check and the create are one step under the
        // project's writer lock, held to the end of the command, so of several inits at
        // once one creates the session and each other refuses as one after it would; none
        // draws a second session under a suffixed key. Taking the lock writes
        // `.chough/local/`, so the session's own refusals come first, in the order
        // `sessions::create` makes them, and a refused init still writes nothing.
        sessions::ensure_key(&key)?;
        leaks::check_name(leaks::Local::current(), "key", &key)?;
        let mut draft =
            checkpoint::new_checkpoint(objective.clone(), intent_scope.clone(), modules.clone());
        draft.meta.id = identity::dated_name(&identity::utc_date(records::now()?), &key, "session");
        draft.meta.aliases = vec![key.clone()];
        stage::log_start(root, &mut draft, &objective)?;
        checkpoint::render_counted(&draft)?;
        // A busy refusal names the folder this creates, not another session's
        // checkpoint (#352 s3 class).
        checkpoint::lock_checkpoint_writing(root, ".chough/sessions/")?;
        ensure!(
            sessions::open_ids(root)?.is_empty(),
            "{OPEN_SESSION_REFUSAL}"
        );
        let id = sessions::create(root, &key, objective, intent_scope, modules)?;
        created.push(sessions::session_file(&id));
    }
    // REQ-records-002: the records tree's reading guide, create-only; the cases folder
    // and the Git-ignored local folder.
    if write_new(root, ".chough/README.md", sessions::README)? {
        created.push(".chough/README.md".to_string());
    } else {
        preserved.push(".chough/README.md".to_string());
    }
    std::fs::create_dir_all(local_path(root, ".chough/cases")?)?;
    write_new(root, ".chough/local/.gitignore", "*\n")?;
    for (name, content) in files {
        if write_new(root, &name, content)? {
            created.push(name);
        } else {
            preserved.push(name);
        }
    }
    // REQ-cli-043: with the librarian on, the knowledge directory exists from the start.
    let library = library::create_at_init(root);
    // REQ-cli-047: the merge attributes and drivers, so two branches merge clean.
    let mut merge = library::merge_at_init(root);
    // REQ-cli-001 (#386): several inits at once contend for Git's config lock. A driver
    // another run set meanwhile is current; one still missing is set again, a few times
    // with a short wait, before a refusal is reported.
    if merge["drivers"]["status"] == "refused" {
        for attempt in 1..=5u64 {
            let missing = library::missing_merge_drivers(root);
            if missing.is_empty() {
                merge["drivers"] = json!({"status": "current"});
                break;
            }
            match library::set_merge_drivers(root, &missing) {
                Ok(()) => {
                    merge["drivers"] = json!({"status": "set", "set": missing});
                    break;
                }
                Err(error) if attempt == 5 => {
                    merge["drivers"] = json!({"status": "refused", "reason": format!("{error:#}")});
                }
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(25 * attempt)),
            }
        }
    }
    let mut output = json!({
        "schema_version": 1,
        "created": created,
        "preserved": preserved,
        "hosts": hosts,
        "library": library,
        "merge": merge,
        // REQ-records-014: the same advice `chough doctor` gives, or null.
        "records_in_verification": doctor::exclusions(root).advice(),
    });
    // REQ-cli-016: Claude Code reaches the shared copy through CLAUDE.md, which init
    // never writes, so it prints the line to add.
    if hosts.iter().any(|host| host == "claude") {
        output["claude_md"] = skill::claude_md_hint(root);
    }
    print_json(&output)
}

/// The one native status read of a report, made whenever SpecSync is configured.
fn native_read(root: &Path, change: Option<&str>) -> Result<Option<NativeJson>> {
    if !stage::native_configured(root)? {
        return Ok(None);
    }
    Ok(Some(match change {
        Some(change) => native::report_status(root, change),
        None => native_json(root, "specsync", &["change", "status", "--json"]),
    }))
}

/// What `status` and `next` share: the session, the one native read, the gate for the
/// next main stage on that response and the next valid action (REQ-cli-021).
struct Assessment {
    session: Session,
    native: Option<NativeJson>,
    gate: Option<(String, stage::Gate)>,
    action: stage::Action,
    history: Option<Value>,
    /// The approved-delta result (REQ-cli-022); None for a schema 1 session.
    deltas: Option<String>,
    open_bugs: Vec<Value>,
    blocking: Vec<String>,
    unrelated_blocking: Vec<String>,
}

fn assess(root: &Path) -> Result<Assessment> {
    let session = read_session(root)?;
    let checkpoint = match &session {
        Session::V2(checkpoint) => Some(checkpoint.as_ref()),
    };
    let change = checkpoint.and_then(|checkpoint| checkpoint.native_change.as_deref());
    let native = native_read(root, change)?;
    let open_bugs = bugs::open_backlog(root)?;
    let (blocking, unrelated_blocking) = match checkpoint {
        Some(checkpoint) => {
            let found = bugs::open_blocking(root, checkpoint)?;
            (found.stops, found.warns)
        }
        None => (Vec::new(), Vec::new()),
    };
    let history_read = checkpoint.map(|checkpoint| {
        history::selected(
            checkpoint,
            history::RECENT_EVENTS,
            history::RECENT_BYTES,
            true,
        )
    });
    let history = history_read.as_ref().map(|read| json!({"partial":read.partial,"events_read":read.records.len(),"bytes_read":read.bytes,"source":"the session timeline"}));
    let (gate, mut action, deltas) = match checkpoint {
        None => (
            None,
            stage::Action {
                action: "Run `chough migrate`, then `chough next` again.".into(),
                reason: "A schema 1 session works for context and status only; migration keeps its original bytes.".into(),
                command: Some("chough migrate".into()),
            },
            None,
        ),
        Some(checkpoint) => {
            let state = stage::native_state_from(root, change, native.as_ref())?;
            let (gate, action) = stage::assess(
                root,
                checkpoint,
                &state,
                &blocking,
                &unrelated_blocking,
                history_read.as_ref(),
            );
            (gate, action, Some(stage::delta_summary(root, change, &state)))
        }
    };
    if let Some(read) = &history_read
        && !read.partial.is_empty()
    {
        action.reason = format!(
            "History partial or unknown: {}. {}",
            read.partial.join("; "),
            action.reason
        );
    }
    Ok(Assessment {
        history,
        session,
        native,
        gate,
        action,
        deltas,
        open_bugs,
        blocking,
        unrelated_blocking,
    })
}

fn not_configured() -> records::Section {
    records::Section {
        source: "specsync change status --json".into(),
        state: "not-configured".into(),
        content: "No native SpecSync configuration found; lifecycle state is unknown.".into(),
    }
}

fn status(root: &Path, environment: Option<&str>) -> Result<Value> {
    let phase = std::time::Instant::now();
    let assessment = assess(root)?;
    records::trace_phase("status.assess", phase);
    let session = &assessment.session;
    let current = evidence::snapshot(root);
    let reads = evidence::Reads::new(root);
    let phase = std::time::Instant::now();
    let observations = reads.observations(&current, environment)?;
    records::trace_phase("status.observations", phase);
    let phase = std::time::Instant::now();
    let observation_references = reads.reference_labels(&current, environment)?;
    records::trace_phase("status.references", phase);
    let stage_report = match session {
        Session::V2(checkpoint) => json!({
            "schema": 2,
            "stage": checkpoint.stage,
            "native_change": checkpoint.native_change,
            // #361: why the session needs no native change, once it said so.
            "no_native_change": checkpoint.no_native_change,
            // REQ-cli-007 (#353): the session's pull request, when it has one.
            "pr": (!checkpoint.meta.pr.is_empty()).then(|| checkpoint.meta.pr.clone()),
            "gate": assessment.gate.as_ref().map(|(target, gate)| json!({"to": target, "allowed": gate.allowed, "label": gate.label, "detail": gate.detail})),
            "valid_transitions": stage::valid_transitions(checkpoint),
            "awaiting_human": checkpoint.awaiting_human,
            "gates": open_gates(checkpoint, usize::MAX),
            "blockers": checkpoint.blockers,
            "open_questions": checkpoint.open_questions,
            "references": checkpoint.references,
        }),
    };
    let verification_warning = policy::verification_warning(
        root,
        assessment
            .native
            .as_ref()
            .and_then(|native| native.value.as_ref())
            .and_then(|value| value.pointer("/summary/verification_commands")),
    )?;
    let (native_status, native_summary) = match &assessment.native {
        None => (serde_json::to_value(not_configured())?, Value::Null),
        Some(native) => (
            serde_json::to_value(&native.section)?,
            native
                .value
                .as_ref()
                .and_then(|value| value.get("summary"))
                .map_or(Value::Null, |summary| {
                    json!({
                        "state": summary.get("state"),
                        "next_action": summary.get("next_action").map(|next| match next.as_str() {
                            Some(text) => Value::from(stage::shown_native_next(text)),
                            None => next.clone(),
                        }),
                    })
                }),
        ),
    };
    // REQ-history-015: the corrected text of a corrected next action or decision.
    let corrections = match session {
        Session::V2(checkpoint) => history::corrections(checkpoint),
    };
    // BUG-0023: status leads with the short summary `next` gives, so the first screen
    // holds the stage, the next action and its command, the open gates and blockers.
    // Status is the full report, so the next valid action is whole, never cut
    // mid-command as `next`'s bounded view cuts it (fresh-eyes finding 12).
    let summary = match session {
        Session::V2(checkpoint) => json!({
            "stage": {
                "current": checkpoint.stage.current,
                "status": checkpoint.stage.status,
                "iteration": checkpoint.stage.iteration,
            },
            "native_change": checkpoint.native_change,
            "next_valid_action": {
                "action": corrections.apply(&assessment.action.action),
                "reason": assessment.action.reason,
                "command": assessment.action.command,
            },
            "gates": open_gates(checkpoint, LIST_LIMIT),
            "blockers": listed(checkpoint.blockers.iter()),
            // REQ-cli-069: a merge or rebase in progress, when there is one.
            "git_operation": doctor::git_operation(root).map(|git| git.view()),
        }),
    };
    Ok(json!({
        "schema_version": 1,
        "summary": summary,
        "objective": session.objective(),
        "session_next_action": corrections.apply(session.next_action()),
        "next_valid_action": corrections.apply(&assessment.action.action),
        "corrections": corrections.view(),
        "decisions": match session {
            Session::V2(checkpoint) => checkpoint.decisions.iter().map(|decision| corrections.decision(decision)).collect::<Vec<_>>(),
        },
        "checkpoint": stage_report,
        "direct_writes": direct_writes::view(root, match session {
            Session::V2(checkpoint) => checkpoint.native_change.as_deref(),
        }),
        "transition_history": assessment.history,
        "last_actor": match session {
            Session::V2(checkpoint) => history::last_actor(checkpoint),
        },
        "native_next_action_authority": "Read native_specsync output for the native state and its next action before changing lifecycle state; an approval or review it names is the human's decision, recorded at a human gate, never run by the agent.",
        "native_specsync": native_status,
        "native_summary": native_summary,
        "native_verification_warning": verification_warning,
        "snapshot": match &current { Ok(value) => serde_json::to_value(value)?, Err(error) => json!({"unknown": error.to_string()}) },
        "evidence_state": if observations.is_empty() { "missing" } else { "observations-present-not-acceptance" },
        "observations": observations,
        "observation_references": observation_references,
        "observation_label_note": "current: present with matching inputs; historical: present but stale; removed: not carried by the 0.6.0 migration, as its receipt records; ambiguous: a merge left two records with that name, and the row names its places; unavailable: missing. Removed, ambiguous and unavailable observations never count as current, passed or verifying evidence.",
        // REQ-records-006 (#367): a value given on the command line, shown only clean.
        "environment": environment.map(|environment| crate::leaks::shown("environment", environment)),
        "open_bugs": assessment.open_bugs,
        "blocking_bugs": assessment.blocking,
        "unrelated_blocking_bugs": assessment.unrelated_blocking,
        "human_approval": "unknown; Chough does not authenticate human identity or approval",
        "delivery": "unknown; a recorded observation does not establish deployment or release",
    }))
}

/// Each form of the next view is at most this many bytes, the context bound.
const NEXT_LIMIT: usize = records::LIMIT;
/// Entries shown per list, and bytes kept of each string taken from a record.
const LIST_LIMIT: usize = 10;
const STRING_LIMIT: usize = 512;
const CUT: &str = " [cut]";
/// Entries shown of the newest decisions, of a failure's linked bugs and of archived
/// lesson bundles; the bundles shown are the librarian's hot archives (KNOW-8).
const DECISION_LIMIT: usize = 5;
const LINKED_BUG_LIMIT: usize = 3;
const BUNDLE_LIMIT: usize = library::HOT_ARCHIVES;
/// Decision prefixes read best-effort; any other entry is shown whole.
const DECISION_KINDS: [&str; 3] = ["decided", "rejected", "failed"];
const ARCHIVED_CHANGES: &str = ".specsync/archive/changes";
/// The lists the next view may shorten, each with its total kept, as JSON pointers.
const LISTS: [&str; 9] = [
    "/awaiting_human/items",
    "/blockers/items",
    "/open_questions/items",
    "/blocking_bugs/items",
    "/observations/items",
    "/decisions/items",
    "/last_failure/bugs/items",
    "/lessons/sources/items",
    "/lessons/archived_bundles/items",
];

/// The bytes `character` takes inside a JSON string, as serde_json escapes it.
fn escaped_width(character: char) -> usize {
    match character {
        '"' | '\\' | '\u{8}' | '\u{c}' | '\n' | '\r' | '\t' => 2,
        character if character < ' ' => 6,
        character => character.len_utf8(),
    }
}

/// Cut text at a character boundary so that it takes at most STRING_LIMIT bytes both
/// raw and escaped in JSON, marking the cut. A control character escapes to six bytes,
/// so the escaped width, not the raw length, bounds the JSON form.
fn cut(text: &str) -> String {
    if text.chars().map(escaped_width).sum::<usize>() <= STRING_LIMIT {
        return text.to_string();
    }
    let mut width = 0;
    let mut end = 0;
    for (index, character) in text.char_indices() {
        width += escaped_width(character);
        if width > STRING_LIMIT - CUT.len() {
            break;
        }
        end = index + character.len_utf8();
    }
    format!("{}{CUT}", &text[..end])
}

/// Cut text as [`cut`] does, but never inside a command (F5, REQ-cli-021): each
/// backticked span stays whole wherever it falls, only the text around the spans counts
/// toward the bound and is cut, and the spans after the cut follow the marker in order,
/// each after one space the bound also counts.
fn cut_around_commands(text: &str) -> String {
    if text.chars().map(escaped_width).sum::<usize>() <= STRING_LIMIT {
        return text.to_string();
    }
    let commands = text.matches('`').count() / 2;
    let mut budget = STRING_LIMIT.saturating_sub(CUT.len() + commands);
    let mut kept = String::new();
    let mut was_cut = false;
    let mut rest = text;
    while !rest.is_empty() {
        // The text up to the next command, a backtick through the next backtick; an
        // unpaired backtick is text.
        let (prose, command, after) = match rest.find('`').and_then(|open| {
            rest[open + 1..]
                .find('`')
                .map(|close| (open, open + close + 2))
        }) {
            Some((open, end)) => (&rest[..open], &rest[open..end], &rest[end..]),
            None => (rest, "", ""),
        };
        if !was_cut {
            let mut end = 0;
            for (index, character) in prose.char_indices() {
                let width = escaped_width(character);
                if width > budget {
                    was_cut = true;
                    break;
                }
                budget -= width;
                end = index + character.len_utf8();
            }
            kept.push_str(&prose[..end]);
            if was_cut {
                kept.push_str(CUT);
            }
        }
        if !command.is_empty() {
            if was_cut {
                kept.push(' ');
            }
            kept.push_str(command);
        }
        rest = after;
    }
    kept
}

/// Print a report as pretty JSON with its `summary` first (BUG-0023), the rest in the
/// usual key order.
fn print_summary_first(report: &Value) -> Result<()> {
    let mut rest = report.clone();
    let Some(summary) = rest.as_object_mut().and_then(|map| map.remove("summary")) else {
        return print_json(report);
    };
    let rest = records::json_text(&rest, true)?;
    let summary = records::json_text(&summary, true)?.replace('\n', "\n  ");
    match rest.strip_prefix("{\n") {
        Some(body) => println!("{{\n  \"summary\": {summary},\n{body}"),
        None => println!("{{\n  \"summary\": {summary}\n}}"),
    }
    Ok(())
}

/// The first `limit` open gates with the stage each holds and the native step each
/// drives (REQ-cli-030).
fn open_gates(checkpoint: &checkpoint::Checkpoint, limit: usize) -> Vec<Value> {
    checkpoint
        .awaiting_human
        .iter()
        .take(limit)
        .map(|gate| {
            let meta = session_md::gate(checkpoint, gate);
            json!({"gate": cut(gate), "holds": meta.holds, "drives": meta.drives})
        })
        .collect()
}

fn listed<'a>(items: impl ExactSizeIterator<Item = &'a String>) -> Value {
    let total = items.len();
    json!({"total": total, "items": items.take(LIST_LIMIT).map(|item| cut(item)).collect::<Vec<_>>()})
}

/// One checkpoint decision split by the `decided:`, `rejected:` or `failed:` convention:
/// a prefixed entry's reason is the text after its last ` because `; any other entry is
/// shown whole with no kind and no reason.
fn decision(entry: &str) -> Value {
    let prefixed = DECISION_KINDS.iter().find_map(|kind| {
        entry
            .strip_prefix(kind)
            .and_then(|rest| rest.strip_prefix(':'))
            .map(|rest| (*kind, rest.trim_start()))
    });
    match prefixed {
        Some((kind, rest)) => match rest.rsplit_once(" because ") {
            Some((text, reason)) => json!({"kind": kind, "text": cut(text), "reason": cut(reason)}),
            None => json!({"kind": kind, "text": cut(rest), "reason": null}),
        },
        None => json!({"kind": null, "text": cut(entry), "reason": null}),
    }
}

/// The most recent decisions, newest first, with their total.
fn decisions(entries: &[String]) -> Value {
    json!({
        "total": entries.len(),
        "items": entries.iter().rev().take(DECISION_LIMIT).map(|entry| decision(entry)).collect::<Vec<_>>(),
    })
}

/// The failed observation with the greatest recorded time, ties to the greater ID, and
/// every bug that links it, by bug ID. Recorded fields only: never file times or order.
/// It is an open session's entry, or a receipt an archived story or a bug holds, as it
/// is after a migration or once its session finished (REQ-cli-021).
fn last_failure(root: &Path) -> Result<Value> {
    // (observed, id, claim) of every failed observation.
    let mut failed: Vec<(u64, String, String)> = evidence::load_all(root)?
        .into_iter()
        .filter(|record| record.outcome == evidence::Outcome::Failed)
        .map(|record| (record.observed_at_unix_seconds, record.id, record.summary))
        .collect();
    let receipt = |map: &[(String, String)]| -> Option<(u64, String, String)> {
        let get = |key: &str| {
            map.iter()
                .find(|(name, _)| name == key)
                .map(|(_, value)| value.clone())
        };
        (get("result")? == "failed").then_some(())?;
        let observed = session_md::parse_time(&get("observed")?).ok()?;
        Some((observed, get("id")?, get("claim").unwrap_or_default()))
    };
    failed.extend(
        bugs::receipts(root)?
            .iter()
            .filter_map(|(_, map)| receipt(map)),
    );
    for (name, story) in bugs::records_in(
        root,
        ".chough/archive/sessions",
        markdown::Kind::Story.bound(),
    ) {
        // REQ-history-006: `## Receipts`, or an older story's front matter.
        failed.extend(
            story
                .story_receipts(&name)
                .unwrap_or_default()
                .iter()
                .filter_map(|map| receipt(map)),
        );
    }
    let Some((observed, id, claim)) = failed
        .into_iter()
        .max_by(|left, right| (left.0, &left.1).cmp(&(right.0, &right.1)))
    else {
        return Ok(Value::Null);
    };
    let mut linked: Vec<(String, String)> = bugs::observation_references(root)?
        .into_iter()
        .filter(|(_, ids)| ids.contains(&id))
        .filter_map(|(label, _)| {
            let (id, status) = label.split_once(' ')?;
            Some((id.to_string(), status.to_string()))
        })
        .collect();
    linked.sort();
    Ok(json!({
        "id": id,
        "observed_at_unix_seconds": observed,
        "summary": cut(&claim),
        "bugs": {
            "total": linked.len(),
            "items": linked.iter().take(LINKED_BUG_LIMIT).map(|(id, status)| json!({"id": id, "status": status})).collect::<Vec<_>>(),
        },
    }))
}

/// The 1-based line of the first line that is exactly `## Lessons`. A module's
/// `context.md` is a native spec file, so it is searched at any size (REQ-cli-034),
/// line by line without loading the whole file. Ok(None) for a missing file, Err with a
/// note when it cannot be read.
fn lessons_heading(path: &Path) -> std::result::Result<Option<Option<usize>>, String> {
    use std::io::BufRead;
    let file = match std::fs::File::open(path) {
        Ok(file) => file,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(format!("cannot be read: {error}")),
    };
    let mut reader = std::io::BufReader::new(file);
    let mut line = Vec::new();
    let mut number = 0;
    loop {
        line.clear();
        match reader.read_until(b'\n', &mut line) {
            Ok(0) => return Ok(Some(None)),
            Ok(_) => {}
            Err(error) => return Err(format!("cannot be read: {error}")),
        }
        number += 1;
        let mut text = line.as_slice();
        if let Some(rest) = text.strip_suffix(b"\n") {
            text = rest;
        }
        while let Some(rest) = text.strip_suffix(b"\r") {
            text = rest;
        }
        if text == b"## Lessons" {
            return Ok(Some(Some(number)));
        }
    }
}

/// Where each module's lessons live, as SpecSync briefs them: `<module>.3md` when
/// present, otherwise the Lessons section of `context.md`. No lesson text is read out.
/// A path that `local_path` refuses (a symlink, for one) gets a note instead of failing
/// the view.
fn lesson_source(root: &Path, module: &str) -> Value {
    let native = format!("specs/{module}/{module}.3md");
    let context = format!("specs/{module}/context.md");
    let unreadable = |error: anyhow::Error| json!({"module": module, "path": context, "section_line": null, "note": format!("cannot be read: {error}")});
    match local_path(root, &native) {
        Ok(path) if path.is_file() => {
            return json!({"module": module, "path": native, "section_line": null, "note": null});
        }
        Ok(_) => {}
        Err(error) => return unreadable(error),
    }
    let path = match local_path(root, &context) {
        Ok(path) => path,
        Err(error) => return unreadable(error),
    };
    let (line, note) = match lessons_heading(&path) {
        Ok(Some(Some(line))) => (Some(line), None),
        Ok(Some(None)) => (None, Some("no Lessons section".to_string())),
        Ok(None) => (None, Some("missing".to_string())),
        Err(note) => (None, Some(note)),
    };
    json!({"module": module, "path": context, "section_line": line, "note": note})
}

/// Archived SpecSync lesson bundles for the librarian's hot archives: the newest 3 by
/// recorded finalization timestamp, then directory, read with the librarian's own rule
/// (`library::archive_order`), so hidden or non-UTF-8 directories and archives without
/// a readable `finalization.json` naming their change are not counted. A hot archive
/// without a `lesson-bundle.md` is shown with `(missing)`. Nothing records which were
/// folded. When the archives cannot be read (a symlinked archive directory, for one),
/// none is listed and `note` carries the same error `library index` refuses with.
fn archived_bundles(root: &Path) -> Result<Value> {
    let found = match library::archive_order(root) {
        Ok(found) => found,
        Err(error) => {
            return Ok(json!({
                "total": 0,
                "items": [],
                "note": cut(&format!("cannot be read: {error:#}")),
            }));
        }
    };
    Ok(json!({
        "total": found.len(),
        "items": found.iter().take(BUNDLE_LIMIT).map(|archive| {
            let path = format!("{ARCHIVED_CHANGES}/{}/lesson-bundle.md", archive.dir);
            cut(&if archive.lesson_bundle { path } else { format!("{path} (missing)") })
        }).collect::<Vec<_>>(),
    }))
}

/// The lesson pointer: each module's native lesson source and the archived bundles.
fn lessons(root: &Path, modules: &[String]) -> Result<Value> {
    let sources = modules
        .iter()
        .take(LIST_LIMIT)
        .map(|module| lesson_source(root, module))
        .collect::<Vec<_>>();
    Ok(json!({
        "sources": {"total": modules.len(), "items": sources},
        "archived_bundles": archived_bundles(root)?,
    }))
}

/// The command that opens the next session, as the move into done names it.
const NEW_SESSION: &str = "chough session new <key> --objective \"<outcome>\"";

/// The view `next` and `status` give while a path under `.chough/` is unmerged
/// (REQ-cli-069): the merge or rebase in progress and finishing or aborting it as the
/// next action, with no record read, since Chough's records are mid-conflict.
fn merge_in_progress(git: &doctor::GitOperation) -> Value {
    json!({
        "session": null,
        "git_operation": git.view(),
        "next_valid_action": {
            "action": "Finish or abort the Git operation first; Chough reads and writes its records again once nothing under .chough/ is unmerged.",
            "reason": "Paths under .chough/ are unmerged, so Chough's records are mid-conflict and every write refuses.",
            "command": "git status",
        },
    })
}

/// Pin the session `name` names for this command (REQ-cli-037): an open session by ID,
/// alias or bare slug, as `chough session use` resolves it, which every read and write of
/// the command then uses; the shared pointer is not touched. A name that is not an open
/// session refuses before anything is read or written.
fn pin_session(root: &Path, name: &str, source: &str) -> Result<()> {
    let resolved = sessions::resolve_open(root, name);
    // REQ-records-006 (#367): the name is shown only when it holds no leak and no control
    // character; otherwise the refusal says what the option or variable holds.
    let held = leaks::unshowable(name);
    // #334: with no session open at all, the way on is a new session, which `chough
    // session list` would not show. The detail still says when the named session is
    // archived, and an option is dropped where the variable is unset.
    if sessions::open_ids(root)?.is_empty() {
        let leave = if source.starts_with("--") {
            "drop"
        } else {
            "unset"
        };
        let names = match (&held, &resolved) {
            (Some(held), _) => format!("{source} holds {held}, and no session is open"),
            (None, Err(error)) => {
                format!("{source} names {name}, but no session is open ({error:#})")
            }
            (None, Ok(_)) => format!("{source} names {name}, but no session is open"),
        };
        bail!(
            "refused:session-not-open: {names}; run `chough session new <key>` to start one, or {leave} {source}; nothing was written"
        );
    }
    let id = resolved.map_err(|error| {
        let names = match &held {
            Some(held) => format!("{source} holds {held}, so it names no open session"),
            None => format!("{source} names {name}, which is not an open session ({error:#})"),
        };
        anyhow::anyhow!(
            "refused:session-not-open: {names}; run `chough session list` for the open ones; nothing was written"
        )
    })?;
    sessions::pin(root, &sessions::session_file(&id));
    Ok(())
}

/// REQ-cli-080: the ID of the open session or archived story doctor's `--session` (or
/// `CHOUGH_SESSION`) names; an open one is pinned as any command's is (REQ-cli-037).
fn doctor_scope(root: &Path, name: &str, source: &str) -> Result<String> {
    let file = sessions::resolve_any(root, name).map_err(|error| {
        let names = match leaks::unshowable(name) {
            Some(held) => format!("{source} holds {held}, so it names no session"),
            None => format!(
                "{source} names {name}, which is neither an open session nor an archived story ({error:#})"
            ),
        };
        anyhow::anyhow!(
            "refused:session-not-found: {names}; run `chough session list` for the sessions; nothing was written"
        )
    })?;
    if sessions::resolve_open(root, name).is_ok() {
        pin_session(root, name, source)?;
    }
    let path = Path::new(&file);
    let id = if path.file_name().is_some_and(|name| name == "session.md") {
        path.parent().and_then(Path::file_name)
    } else {
        path.file_stem()
    };
    id.and_then(|id| id.to_str())
        .map(str::to_string)
        .ok_or_else(|| anyhow::anyhow!("refused: {file} names no session; nothing was written"))
}

/// The next view with no open session, the normal state after the move into done
/// archives one (REQ-cli-021, REQ-history-006): that no session is open and the command
/// that opens the next one, as text or compact JSON, with no session to read.
/// REQ-cli-016 (#361): the one line `next` shows while a skill file is outdated.
const SKILL_NUDGE: &str = "Skill files are outdated: run `chough skill update`";

/// The line after it when a skill folder was not inspected: plain
/// `chough skill update` is refused there, so the update is named per host.
fn host_update_line(updates: &[String]) -> Option<String> {
    if updates.is_empty() {
        return None;
    }
    let named: Vec<String> = updates.iter().map(|run| format!("`{run}`")).collect();
    Some(format!(
        "A skill folder was not inspected, and `chough skill update` alone is refused there: run {}",
        named.join(" and ")
    ))
}

/// REQ-cli-021 (#371): finishing the first archived session whose folder still holds
/// files: commit what is not committed, then `chough doctor --fix`. None while no folder
/// does, or where Git cannot be read, as in a project that is not a repository, where no
/// commit can finish it. `next` names it first, as its next valid action with no session
/// open and on the line below the objective with one open.
fn archive_finish(root: &Path) -> Option<Value> {
    let unfinished = sessions::unfinished_archives(root).ok()?;
    let id = unfinished.first()?;
    let mut commit = sessions::archive_to_commit(root, id)?;
    // The story the finish waits on, from the same check as doctor's finding: one Git
    // ignores never shows in `git status`, and is added with `-f` (#389).
    let mut forced = vec![];
    if let Some((story, true)) = sessions::held_story(root, id) {
        commit.retain(|path| *path != story);
        forced.push(story);
    }
    let command = if commit.is_empty() && forced.is_empty() {
        "chough doctor --fix".to_string()
    } else {
        // Each file by name, so macOS metadata stays out and every Git stages the story;
        // the message names the journal post only when there is one.
        let post = commit.iter().any(|path| !path.starts_with(".chough/"));
        format!(
            "{} && chough doctor --fix",
            sessions::commit_command(
                &commit,
                &forced,
                &format!(
                    "Archive the {id} session{}.",
                    if post { " and its journal post" } else { "" }
                )
            )
        )
    };
    commit.extend(forced);
    // An entry the story does not hold stays until it is moved or dropped by hand, as the
    // finding's way out says (#381).
    let kept = sessions::unheld_files(root, id).is_ok_and(|files| !files.is_empty());
    let action = if !commit.is_empty() {
        format!(
            "Finish the archive of session {id}: commit {}, then run chough doctor --fix.",
            commit.join(", ")
        )
    } else if kept {
        format!(
            "Finish the archive of session {id} with chough doctor --fix, then move or drop by hand each entry it keeps, as its finding says."
        )
    } else {
        format!("Finish the archive of session {id} with chough doctor --fix.")
    };
    Some(json!({
        "session": id,
        "others": unfinished.len() - 1,
        "action": action,
        "reason": format!("There is no open session: the move into done archived session {id}, and its folder stays until its files are committed and `chough doctor --fix` removes them; then start the next piece of work with `chough session new <key>`."),
        "command": command,
    }))
}

/// REQ-records-017 (chough #539): the pending archive move `next` routes to review, or
/// null when none waits. A marker whose move is committed at HEAD is completed and its
/// marker removed on the read (REQ-history-017).
fn pending_archive_view(root: &Path) -> Value {
    pending_archive_value(&sessions::pending_archives(root).unwrap_or_default())
}

/// The first pending move as the views print it, with the count of the others.
fn pending_archive_value(pending: &[sessions::PendingArchive]) -> Value {
    let Some(first) = pending.first() else {
        return Value::Null;
    };
    json!({
        "session": first.id,
        "marker": first.marker,
        "story": first.story,
        "moved": first
            .moved
            .iter()
            .map(|(from, to)| json!({"from": from, "to": to}))
            .collect::<Vec<_>>(),
        "others": pending.len() - 1,
        "action": first.next_action(),
    })
}

fn no_open_session(root: &Path, as_json: bool) -> String {
    // REQ-cli-016 (#361): the skill nudge shows with no session open too.
    let scan = skill::known_outdated(root);
    let skill_outdated = scan.outdated.len();
    let host_updates = scan.host_updates();
    // REQ-records-017 (chough #539): a pending archive move is routed to review before
    // any deletion instruction; while one waits, nothing is told to delete.
    let pending = sessions::pending_archives(root).unwrap_or_default();
    let action = match pending.first() {
        Some(first) => json!({
            "action": first.next_action(),
            "reason": format!(
                "The archive of session {} moved its files but could not commit the move; {} names the move and its paths, and the pending state clears only when the move completes or a human reviews it.",
                first.id, first.marker
            ),
            "command": format!("cat {}", first.marker),
        }),
        None => match archive_finish(root) {
            Some(finish) => json!({
                "action": finish["action"],
                "reason": finish["reason"],
                "command": finish["command"],
            }),
            None => json!({
                "action": "Start the next piece of work in a new session.",
                "reason": "There is no open session, the normal state after the move into done archives one.",
                "command": NEW_SESSION,
            }),
        },
    };
    if as_json {
        return format!(
            "{}\n",
            records::escape_json_controls(
                json!({
                    "session": null,
                    "skill_outdated": skill_outdated,
                    "skill_update": host_updates,
                    "pending_archive": pending_archive_value(&pending),
                    "next_valid_action": action,
                })
                .to_string()
            )
        );
    }
    let nudge = if skill_outdated > 0 {
        let mut lines = vec![SKILL_NUDGE.to_string()];
        lines.extend(host_update_line(&host_updates));
        format!("{}\n", lines.join("\n"))
    } else {
        String::new()
    };
    format!(
        "Session: none open\n{nudge}Next: {}\n  Why: {}\n  Run: {}\n",
        action["action"].as_str().unwrap_or_default(),
        action["reason"].as_str().unwrap_or_default(),
        action["command"].as_str().unwrap_or_default()
    )
}

/// The focused next view (REQ-cli-021): text by default, compact JSON with `--json`.
fn next(root: &Path, environment: Option<&str>, as_json: bool) -> Result<String> {
    let phase = std::time::Instant::now();
    let assessment = assess(root)?;
    records::trace_phase("next.assess", phase);
    let session = &assessment.session;
    let skill_scan = skill::known_outdated(root);
    let checkpoint = match session {
        Session::V2(checkpoint) => Some(checkpoint.as_ref()),
    };
    let change = checkpoint.and_then(|checkpoint| checkpoint.native_change.clone());
    // REQ-history-015: corrections, and the corrected text of what they correct.
    let corrections = checkpoint.map(history::corrections).unwrap_or_default();
    let native_value = assessment
        .native
        .as_ref()
        .and_then(|native| native.value.as_ref());
    let summary = native_value.and_then(|value| value.get("summary"));
    let field = |pointer: &str| summary.and_then(|summary| summary.pointer(pointer));
    // #442: the basis sits beside approval_valid. Absent when status names no
    // definition approval, so a reply without recorded_claims stays as it was.
    let basis = native_value.and_then(change::approval_basis);
    let mut native = json!({
        "change": change,
        "read": assessment.native.as_ref().map_or("not-configured", |native| native.section.state.as_str()),
        "state": field("/state").and_then(Value::as_str).map(cut),
        "approval_valid": field("/approval_valid").and_then(Value::as_bool),
        "correction_valid": field("/correction_valid").and_then(Value::as_bool),
        "terminal_evidence": field("/terminal_evidence/validity").and_then(Value::as_str).map(cut),
        "next_action": field("/next_action").and_then(Value::as_str).map(|next| cut(&stage::shown_native_next(next))),
        "approved_deltas": assessment.deltas.as_deref().map(cut),
    });
    if let Some(basis) = &basis {
        native["approval_basis"] = json!(basis.basis);
        native["approval_relayed_by"] = match &basis.relayed_by {
            Some(recorder) => json!(recorder),
            None => Value::Null,
        };
        native["approval_phrase"] = json!(basis.phrase());
    }

    let current = evidence::snapshot(root);
    let reads = evidence::Reads::new(root);
    let phase = std::time::Instant::now();
    let references = reads.reference_labels(&current, environment)?;
    records::trace_phase("next.references", phase);
    let referenced: std::collections::BTreeSet<&str> = references
        .iter()
        .filter_map(|entry| entry["id"].as_str())
        .collect();
    // The open sessions' entries that nothing references, by ID or alias, from the
    // index the references were labelled with.
    let unreferenced = reads.unreferenced_entries(&referenced)?;
    // F7: each entry once, a superseded run counted apart.
    let attention = reads.needing_attention(
        &references,
        checkpoint.map_or(&[][..], |checkpoint| checkpoint.observations.as_slice()),
    )?;
    let items: Vec<Value> = attention
        .rows
        .iter()
        .take(LIST_LIMIT)
        .map(|entry| {
            let by = entry["referenced_by"].as_array().cloned().unwrap_or_default();
            let mut item = json!({
                "id": entry["id"],
                "label": entry["label"],
                "referenced_by": by.iter().take(3).map(|source| cut(source.as_str().unwrap_or_default())).collect::<Vec<_>>(),
                "referenced_by_total": by.len(),
            });
            // A removed ID names the migration receipt that records it (REQ-records-009);
            // an ambiguous one its places, and a grouped row the form it resolved through.
            if let Some(receipt) = entry["receipt"].as_str() {
                item["receipt"] = json!(cut(receipt));
            }
            if let Some(places) = entry["places"].as_array() {
                item["places"] = json!(
                    places
                        .iter()
                        .take(3)
                        .map(|place| cut(place.as_str().unwrap_or_default()))
                        .collect::<Vec<_>>()
                );
                item["places_total"] = json!(places.len());
            }
            if let Some(resolved) = entry["resolved"].as_str() {
                item["resolved"] = json!(cut(resolved));
            }
            item
        })
        .collect();

    let empty = vec![];
    // REQ-cli-086 (#531): the audit read happens only when another change is
    // open on the base; a failure to run it degrades to no attribution, never
    // a failed next.
    let audit_attribution = change::audit_report(root, change.as_deref()).ok().flatten();
    let modules = match session {
        Session::V2(checkpoint) => &checkpoint.modules,
    };
    let mut view = json!({
        "schema_version": 1,
        "view": "next",
        "objective": cut(session.objective()),
        "stage": checkpoint.map(|checkpoint| json!({
            "current": checkpoint.stage.current,
            "status": checkpoint.stage.status,
            "iteration": checkpoint.stage.iteration,
            "callers": checkpoint.stage.callers.iter().map(|caller| caller.stage.clone()).collect::<Vec<_>>(),
        })),
        // REQ-cli-016 (#361): how many installed skill files are an earlier release's.
        "skill_outdated": skill_scan.outdated.len(),
        "skill_update": skill_scan.host_updates(),
        // REQ-cli-021 (#371): an archived session's folder that still holds files, named
        // first, beside the open session's own next valid action.
        "unfinished_archive": archive_finish(root).map(|finish| json!({
            "session": finish["session"],
            "others": finish["others"],
            "action": finish["action"],
            "command": finish["command"],
        })),
        // REQ-records-017 (chough #539): a pending archive move routes to review, naming
        // the marker and the moved paths, before any deletion.
        "pending_archive": pending_archive_view(root),
        "native_check": native_check::view(root, change.as_deref(), summary)?,
        // REQ-cli-081 (#506): the stage behind the native change, from the status read
        // already made.
        "stage_lag": match (checkpoint, change.as_deref(), field("/state").and_then(Value::as_str)) {
            (Some(checkpoint), Some(change), Some(state)) => drift::lag(checkpoint, state)
                .map_or(Value::Null, |lag| lag.to_json(change)),
            _ => Value::Null,
        },
        "direct_writes": direct_writes::view(root, change.as_deref()),
        "native": native,
        // REQ-cli-086 (#531): audit-finding attribution when another change is
        // open on the base; null otherwise, with no extra native read.
        "audit_attribution": audit_attribution.map(|report| json!({
            "session_change": report.session_change,
            "others": report.others,
            "lines": report.lines,
        })),
        // REQ-cli-021 (#351): why the session needs no native change, once it said so.
        "no_native_change": checkpoint.and_then(|checkpoint| checkpoint.no_native_change.clone()),
        // REQ-cli-007 (#353): the session's pull request, when it has one.
        "pr": checkpoint.map(|checkpoint| checkpoint.meta.pr.clone()).filter(|pr| !pr.is_empty()),
        "native_verification_warning": policy::verification_warning(root, field("/verification_commands"))?,
        // F5: a command shown here is whole, whatever its length; the bound cuts the
        // text around it, and the command field is never cut.
        "next_valid_action": {
            "action": cut_around_commands(&corrections.apply(&assessment.action.action)),
            "reason": cut_around_commands(&assessment.action.reason),
            "command": assessment.action.command,
        },
        "gate": assessment.gate.as_ref().map(|(to, gate)| json!({"to": to, "allowed": gate.allowed, "label": cut_around_commands(&gate.label), "detail": cut_around_commands(&gate.detail)})),
        "awaiting_human": listed(checkpoint.map_or(&empty, |checkpoint| &checkpoint.awaiting_human).iter()),
        "gates": checkpoint.map_or_else(Vec::new, |checkpoint| open_gates(checkpoint, LIST_LIMIT)),
        "blockers": listed(checkpoint.map_or(&empty, |checkpoint| &checkpoint.blockers).iter()),
        "open_questions": listed(checkpoint.map_or(&empty, |checkpoint| &checkpoint.open_questions).iter()),
        "inbox": match checkpoint {
            Some(checkpoint) if !checkpoint.meta.id.is_empty() => {
                sessions::inbox_notice(root, &checkpoint.meta.id)?
            }
            _ => json!({"unfolded": 0, "from": [], "from_total": 0}),
        },
        "blocking_bugs": listed(assessment.blocking.iter()),
        "unrelated_blocking_bugs": listed(assessment.unrelated_blocking.iter()),
        "other_open_bugs": assessment.open_bugs.len().saturating_sub(assessment.blocking.len()),
        "observations": {
            "needs_attention_total": attention.rows.len(),
            "items": items,
            "referenced_current": attention.current,
            "superseded": attention.superseded,
            "unreferenced": unreferenced,
        },
        "decisions": decisions(
            &checkpoint
                .map_or(&empty, |checkpoint| &checkpoint.decisions)
                .iter()
                .map(|decision| corrections.decision(decision))
                .collect::<Vec<_>>(),
        ),
        "corrections": corrections.view(),
        "last_actor": checkpoint.and_then(history::last_actor),
        "last_failure": last_failure(root)?,
        "lessons": lessons(root, modules)?,
        "knowledge": library::pointer(root),
        // REQ-records-014: when Chough's own writes are safe in the native order.
        "chough_writes": doctor::exclusions(root).writes(),
        // REQ-cli-069: a merge or rebase in progress, when there is one.
        "git_operation": doctor::git_operation(root).map(|git| git.view()),
        // REQ-records-006 (#367): a value given on the command line, shown only clean.
        "environment": environment.map(|environment| cut(&crate::leaks::shown("environment", environment))),
        "full_view": "chough status",
        "truncated": false,
    });
    if let Some((session_id, branch)) = sessions::picked_from_branch(root) {
        view["session_branch"] = json!({
            "session": session_id,
            "branch": cut(&branch),
        });
    }
    let phase = std::time::Instant::now();
    let output = if as_json {
        fit(view, |view| {
            format!("{}\n", records::escape_json_controls(view.to_string()))
        })
    } else {
        fit(view, next_text)
    };
    records::trace_phase("next.render", phase);
    Ok(output)
}

/// Render the view, dropping the last entry of the longest list until it fits.
fn fit(mut view: Value, render: impl Fn(&Value) -> String) -> String {
    loop {
        let output = render(&view);
        if output.len() <= NEXT_LIMIT {
            return output;
        }
        let longest = LISTS
            .iter()
            .filter_map(|pointer| {
                let items = view.pointer(pointer)?.as_array()?;
                (!items.is_empty())
                    .then(|| (Value::from(items.clone()).to_string().len(), *pointer))
            })
            .max();
        let Some((_, pointer)) = longest else {
            return output;
        };
        if let Some(items) = view.pointer_mut(pointer).and_then(Value::as_array_mut) {
            items.pop();
        }
        view["truncated"] = Value::Bool(true);
    }
}

/// The text form: the same fields as short lines.
fn next_text(view: &Value) -> String {
    let text = |value: &Value| match value {
        Value::String(text) => text.clone(),
        Value::Null => "unknown".into(),
        other => other.to_string(),
    };
    let mut lines = vec![format!("Objective: {}", text(&view["objective"]))];
    if let Some(picked) = view.get("session_branch").filter(|value| value.is_object()) {
        lines.push(format!(
            "Session: {} (from branch {})",
            text(&picked["session"]),
            text(&picked["branch"])
        ));
    }
    // REQ-cli-007 (#353): the session's pull request, when it has one.
    if let Some(pr) = view["pr"].as_str() {
        lines.push(format!("PR: {pr}"));
    }
    // REQ-cli-069: a merge or rebase in progress shows right below the objective.
    if let Some(git) = view["git_operation"]["text"].as_str() {
        lines.push(format!("Git: {git}"));
    }
    // REQ-cli-016 (#361): one line while any installed skill file is an earlier release's.
    if view["skill_outdated"]
        .as_u64()
        .is_some_and(|count| count > 0)
    {
        lines.push(SKILL_NUDGE.into());
        let updates: Vec<String> = view["skill_update"]
            .as_array()
            .map(|items| {
                items
                    .iter()
                    .filter_map(|item| item.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default();
        lines.extend(host_update_line(&updates));
    }
    // REQ-records-017 (chough #539): reviewing a pending archive move comes before any
    // deletion instruction, and while one waits no deletion is instructed.
    if let Some(action) = view["pending_archive"]["action"].as_str() {
        lines.push(format!("Review: {action}"));
    }
    // REQ-cli-021 (#371): finishing an archive comes first, on one line — unless a
    // pending archive move waits, which routes to review instead (REQ-records-017).
    if view["pending_archive"].is_null()
        && let Some(action) = view["unfinished_archive"]["action"].as_str()
    {
        let others = view["unfinished_archive"]["others"].as_u64().unwrap_or(0);
        // The count goes before `Run:`, so what follows `Run:` is the command alone.
        let more = if others > 0 {
            format!(" {others} more archived session folder(s) wait too; chough doctor names each.")
        } else {
            String::new()
        };
        lines.push(format!(
            "Archive: {action}{more} Run: {}",
            text(&view["unfinished_archive"]["command"])
        ));
    }
    let stage = &view["stage"];
    if stage.is_null() {
        lines.push("Stage: none (schema 1 session)".into());
    } else {
        let callers: Vec<String> = stage["callers"]
            .as_array()
            .into_iter()
            .flatten()
            .map(text)
            .collect();
        let called = if callers.is_empty() {
            String::new()
        } else {
            format!(", called from {}", callers.join(" > "))
        };
        lines.push(format!(
            "Stage: {} ({}, iteration {}{called})",
            text(&stage["current"]),
            text(&stage["status"]),
            text(&stage["iteration"])
        ));
    }
    let native = &view["native"];
    if native["change"].is_null() {
        // F12e: with no change recorded there is no read of it to report; SpecSync's own
        // next step, when it gives one, follows on its line.
        match view["no_native_change"].as_str() {
            // REQ-cli-021 (#351): the session said its work needs none, and why.
            Some(reason) => lines.push(format!("Native change: none needed: {reason}")),
            None => lines.push("Native change: none recorded".into()),
        }
    } else {
        let basis = native["approval_phrase"]
            .as_str()
            .map(|phrase| format!(" ({phrase})"))
            .unwrap_or_default();
        lines.push(format!(
            "Native change: {}: {} (read {}; approval_valid {}{basis}, correction_valid {}, terminal evidence {})",
            text(&native["change"]),
            text(&native["state"]),
            text(&native["read"]),
            text(&native["approval_valid"]),
            text(&native["correction_valid"]),
            text(&native["terminal_evidence"])
        ));
    }
    if let Some(warning) = view["native_verification_warning"].as_str() {
        lines.push(format!("Warning: {warning}"));
    }
    // F8: SpecSync's next step is its own lifecycle's, often a later step than the one
    // to take now, so it is shown for reference and Next alone is the step.
    if native["next_action"].is_string() {
        lines.push(format!(
            "  SpecSync's own next step, for reference (the step to take now is Next): {}",
            text(&native["next_action"])
        ));
    }
    if native["approved_deltas"].is_string() {
        lines.push(format!(
            "  Approved deltas: {}",
            text(&native["approved_deltas"])
        ));
    }
    lines.extend(native_check::lines(&view["native_check"]));
    if view["stage_lag"]["note"].is_string() {
        lines.push(format!("Stage lag: {}", text(&view["stage_lag"]["note"])));
    }
    // REQ-cli-086 (#531): whose audit finding each one is, when another change
    // is open on the base; no lines otherwise.
    if let Some(entries) = view["audit_attribution"]["lines"].as_array() {
        for entry in entries {
            if let Some(entry) = entry.as_str() {
                lines.push(entry.to_string());
            }
        }
    }
    let action = &view["next_valid_action"];
    if let Ok(actor) = serde_json::from_value::<actor::Actor>(view["last_actor"].clone()) {
        // An unauthenticated claim of which agent wrote the newest entry (REQ-records-007).
        lines.push(format!("Last actor: {}", actor.display()));
    }
    lines.push(format!("Next: {}", text(&action["action"])));
    lines.push(format!("  Why: {}", text(&action["reason"])));
    if action["command"].is_string() {
        lines.push(format!("  Run: {}", text(&action["command"])));
    }
    let gate = &view["gate"];
    if gate.is_null() {
        lines.push("Gate: none for the next stage".into());
    } else {
        lines.push(format!(
            "Gate to {}: {}",
            text(&gate["to"]),
            text(&gate["label"])
        ));
        lines.push(format!("  {}", text(&gate["detail"])));
    }
    if let Some(line) = direct_writes::next_line(&view["direct_writes"]) {
        lines.push(line);
    }
    for (key, title) in [
        ("awaiting_human", "Human gates"),
        ("blockers", "Blockers"),
        ("open_questions", "Open questions"),
    ] {
        let total = view[key]["total"].as_u64().unwrap_or(0);
        let items = view[key]["items"].as_array().cloned().unwrap_or_default();
        if total == 0 {
            lines.push(format!("{title}: none"));
            continue;
        }
        lines.push(format!("{title}: {total} open"));
        lines.extend(items.iter().map(|item| {
            // A gate shows the stage it holds and the step it drives (REQ-cli-030).
            let held = (key == "awaiting_human")
                .then(|| {
                    view["gates"]
                        .as_array()?
                        .iter()
                        .find(|gate| gate["gate"] == *item)
                })
                .flatten()
                .map(|gate| {
                    format!(
                        " (holds {}; drives {})",
                        text(&gate["holds"]),
                        text(&gate["drives"])
                    )
                })
                .unwrap_or_default();
            format!("  - {}{held}", text(item))
        }));
        if total > items.len() as u64 {
            lines.push(format!(
                "  {} more; chough status",
                total - items.len() as u64
            ));
        }
    }
    let inbox = &view["inbox"];
    let unfolded = inbox["unfolded"].as_u64().unwrap_or(0);
    if unfolded > 0 {
        let names: Vec<String> = inbox["from"]
            .as_array()
            .into_iter()
            .flatten()
            .map(text)
            .collect();
        let from_total = inbox["from_total"].as_u64().unwrap_or(names.len() as u64);
        let more = if from_total > names.len() as u64 {
            ", ..."
        } else {
            ""
        };
        let from = if names.is_empty() {
            String::new()
        } else {
            format!(" from {}{more}", names.join(", "))
        };
        lines.push(format!(
            "Inbox: {unfolded} unfolded{from} (chough inbox fold)"
        ));
    }
    let blocking = &view["blocking_bugs"];
    let ids: Vec<String> = blocking["items"]
        .as_array()
        .into_iter()
        .flatten()
        .map(text)
        .collect();
    let total = blocking["total"].as_u64().unwrap_or(0);
    let more = if total > ids.len() as u64 {
        ", ..."
    } else {
        ""
    };
    let other = text(&view["other_open_bugs"]);
    lines.push(if total == 0 {
        format!("Blocking bugs: none ({other} other open; chough bug list)")
    } else {
        format!(
            "Blocking bugs: {total} ({}{more}; {other} other open; chough bug list)",
            ids.join(", ")
        )
    });
    let unrelated = &view["unrelated_blocking_bugs"];
    let unrelated_ids: Vec<String> = unrelated["items"]
        .as_array()
        .into_iter()
        .flatten()
        .map(text)
        .collect();
    let unrelated_total = unrelated["total"].as_u64().unwrap_or(0);
    if unrelated_total > 0 {
        let more = if unrelated_total > unrelated_ids.len() as u64 {
            ", ..."
        } else {
            ""
        };
        lines.push(format!(
            "Other blocking bugs: {}{more} (do not block this session)",
            unrelated_ids.join(", ")
        ));
    }
    let observations = &view["observations"];
    let total = observations["needs_attention_total"].as_u64().unwrap_or(0);
    let items = observations["items"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    lines.push(if total == 0 {
        "Observations needing attention: none".into()
    } else {
        format!(
            "Observations needing attention: {total} referenced, not current ({} shown)",
            items.len()
        )
    });
    for item in &items {
        let by: Vec<String> = item["referenced_by"]
            .as_array()
            .into_iter()
            .flatten()
            .map(text)
            .collect();
        lines.push(format!(
            "  {} {} ({})",
            text(&item["id"]),
            text(&item["label"]),
            by.join(", ")
        ));
    }
    let more = total.saturating_sub(items.len() as u64);
    let superseded = observations["superseded"].as_u64().unwrap_or(0);
    lines.push(format!(
        "  {}{} referenced current, {}{} unreferenced.",
        if more > 0 {
            format!("{more} more; ")
        } else {
            String::new()
        },
        text(&observations["referenced_current"]),
        if superseded > 0 {
            format!("{superseded} superseded, ")
        } else {
            String::new()
        },
        text(&observations["unreferenced"])
    ));
    lines.extend(handoff_lines(view, &text));
    if view["environment"].is_string() {
        lines.push(format!("Environment: {}", text(&view["environment"])));
    }
    lines.push("Full view: chough status".into());
    if view["truncated"] == true {
        lines.push(format!(
            "Output truncated at {NEXT_LIMIT} bytes; run chough status."
        ));
    }
    // REQ-records-016 (#366): each line is one line, so a control character in any
    // text it shows is escaped and a line feed is `\n`.
    lines
        .iter()
        .map(|line| leaks::printable(line, true))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

/// The handoff blocks as text lines: decisions, the last failure and the lesson pointer.
fn handoff_lines(view: &Value, text: &dyn Fn(&Value) -> String) -> Vec<String> {
    let items = |value: &Value| value["items"].as_array().cloned().unwrap_or_default();
    let total = |value: &Value| value["total"].as_u64().unwrap_or(0);
    let mut lines = vec![];

    let block = &view["decisions"];
    let shown = items(block);
    if total(block) == 0 {
        lines.push("Decisions: none".into());
    } else {
        lines.push(format!(
            "Decisions ({} of {}, newest first):",
            shown.len(),
            total(block)
        ));
        for item in &shown {
            let kind = if item["kind"].is_string() {
                format!("{}: ", text(&item["kind"]))
            } else {
                String::new()
            };
            let reason = if item["reason"].is_string() {
                format!(" (because {})", text(&item["reason"]))
            } else {
                String::new()
            };
            lines.push(format!("  {kind}{}{reason}", text(&item["text"])));
        }
    }

    let failure = &view["last_failure"];
    if failure.is_null() {
        lines.push("Last failure: none".into());
    } else {
        lines.push(format!(
            "Last failure: {} at {}: {}",
            text(&failure["id"]),
            failure["observed_at_unix_seconds"]
                .as_u64()
                .map_or_else(|| text(&failure["observed_at_unix_seconds"]), timing::utc),
            text(&failure["summary"])
        ));
        let bugs = &failure["bugs"];
        let shown = items(bugs);
        lines.push(if total(bugs) == 0 {
            "  Linked bugs: none".into()
        } else {
            let listed: Vec<String> = shown
                .iter()
                .map(|bug| format!("{} {}", text(&bug["id"]), text(&bug["status"])))
                .collect();
            format!(
                "  Linked bugs: {} ({} of {})",
                listed.join(", "),
                shown.len(),
                total(bugs)
            )
        });
    }

    let sources = &view["lessons"]["sources"];
    let shown = items(sources);
    if total(sources) == 0 {
        lines.push("Lesson sources: none (no modules in the checkpoint)".into());
    } else {
        lines.push(format!(
            "Lesson sources ({} of {} modules):",
            shown.len(),
            total(sources)
        ));
        for source in &shown {
            let detail = if source["section_line"].is_u64() {
                format!(" (## Lessons at line {})", text(&source["section_line"]))
            } else if source["note"].is_string() {
                format!(" ({})", text(&source["note"]))
            } else {
                String::new()
            };
            lines.push(format!(
                "  {}: {}{detail}",
                text(&source["module"]),
                text(&source["path"])
            ));
        }
    }
    let knowledge = &view["knowledge"];
    lines.push(
        match (knowledge["librarian"].as_str(), knowledge["index"].as_str()) {
            (_, Some(index)) => format!("Knowledge index: {index}"),
            (Some("on"), None) => format!(
                "Knowledge index: not built; run `chough library init` to create {}/",
                text(&knowledge["dir"])
            ),
            _ => "Knowledge index: off (librarian opted out)".into(),
        },
    );
    lines.push(format!(
        "Chough writes: {}",
        text(&view["chough_writes"]["text"])
    ));
    let bundles = &view["lessons"]["archived_bundles"];
    let shown = items(bundles);
    if let Some(note) = bundles["note"].as_str() {
        lines.push(format!("Archived lesson bundles: {note}"));
    } else if total(bundles) == 0 {
        lines.push("Archived lesson bundles: none".into());
    } else {
        lines.push(format!(
            "Archived lesson bundles ({} of {}, newest first):",
            shown.len(),
            total(bundles)
        ));
        lines.extend(shown.iter().map(|path| format!("  {}", text(path))));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// Every cut string fits STRING_LIMIT both raw and escaped in JSON, so the next view
    /// stays within its cap whatever characters a record holds.
    #[test]
    fn cut_bounds_the_escaped_width() {
        for text in [
            "\u{1}".repeat(600),
            "\"".repeat(600),
            "\\".repeat(600),
            "\n".repeat(600),
            "é".repeat(600),
            "x".repeat(600),
            format!("{}{}", "x".repeat(500), "\u{1}".repeat(20)),
        ] {
            let kept = cut(&text);
            let escaped = Value::from(kept.clone()).to_string().len() - 2;
            assert!(escaped <= STRING_LIMIT, "{escaped} escaped bytes");
            assert!(kept.ends_with(CUT), "{kept:?}");
        }
        assert_eq!(cut("short \u{1}"), "short \u{1}");
    }

    fn git_in(root: &Path, args: &[&str]) {
        let output = std::process::Command::new("git")
            .current_dir(root)
            .args([
                "-c",
                "user.name=Test",
                "-c",
                "user.email=test@example.invalid",
            ])
            .args([
                "-c",
                "commit.gpgsign=false",
                "-c",
                "init.defaultBranch=main",
            ])
            .args(["-c", "core.autocrlf=false", "-c", "merge.ff=false"])
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    /// Issue #30: the same bound case run in two independent Git roots on separate
    /// branches at the same pinned second keeps distinct identities and valid artifacts
    /// after the branches merge.
    #[test]
    fn same_second_runs_in_two_git_roots_keep_distinct_identities_after_merge() {
        const SECOND: u64 = 1_800_000_000;
        const HI: &str =
            r#"{"hi":1,"export":1,"files":[{"criteria":[{"id":"LIFE-1"}],"retired":[]}]}"#;
        let first = tempfile::tempdir().unwrap();
        let second = tempfile::tempdir().unwrap();
        let a = first.path().canonicalize().unwrap();
        for (path, text) in [
            ("specs/cli/cli.spec.md", "# CLI\n"),
            (
                "specs/cli/requirements.md",
                "### REQ-cli-001\nPreserve files.\n",
            ),
            ("src/input.txt", "input\n"),
            (
                ".chough/cases/cli.cases.toml",
                "profile = \"chough-testing/1\"\nmodule = \"cli\"\n\n[[case]]\nid = \"TC-cli-0001\"\ntitle = \"Shared\"\nstatus = \"active\"\ntrack = \"functional\"\nmethod = \"automated\"\ncriteria = [\"LIFE-1\"]\nrequirements = [\"REQ-cli-001\"]\npaths = [\"src/\"]\nenvironments = [\"local\"]\nartifacts = [\"test-log\"]\nexpected = [\"git prints its version\"]\n\n[case.bind]\nadapter = \"command\"\nargv = [\"git\", \"--version\"]\nexpect_output = [\"git version\"]\n",
            ),
        ] {
            fs::create_dir_all(a.join(path).parent().unwrap()).unwrap();
            fs::write(a.join(path), text).unwrap();
        }
        git_in(&a, &["init", "-q"]);
        init(
            &a,
            Some("Same-second runs".into()),
            None,
            String::new(),
            vec!["cli".into()],
            vec![],
        )
        .unwrap();
        git_in(&a, &["add", "-A"]);
        git_in(&a, &["commit", "-q", "-m", "base"]);
        let b = second.path().canonicalize().unwrap().join("b");
        // Git gets the plain temporary paths: it cannot read Windows `\\?\` verbatim
        // paths, which `canonicalize` returns there.
        git_in(
            second.path(),
            &[
                "clone",
                "-q",
                "--config",
                "core.autocrlf=false",
                first.path().to_str().unwrap(),
                "b",
            ],
        );
        git_in(&a, &["checkout", "-q", "-b", "a"]);
        git_in(&b, &["checkout", "-q", "-b", "b"]);
        // REQ-cli-023: each root runs the case in its own session on its own branch.
        sessions::run(
            &b,
            sessions::SessionCommand::New {
                key: "second-root".into(),
                objective: "Same-second runs, second root".into(),
                intent_scope: String::new(),
                modules: vec!["cli".into()],
            },
        )
        .unwrap();
        let session_of =
            |root: &Path| sessions::id_of(&sessions::checkpoint_path(root).unwrap()).unwrap();
        let (session_a, session_b) = (session_of(&a), session_of(&b));
        assert_ne!(session_a, session_b);

        let (run_a, run_b) = records::with_native_stdout("hi", HI, || {
            records::with_pinned_clock(SECOND, || {
                (
                    cases::run_case(&a, "TC-cli-0001", "local", None).unwrap(),
                    cases::run_case(&b, "TC-cli-0001", "local", None).unwrap(),
                )
            })
        });
        let entry =
            |session: &str, id: &str| format!(".chough/sessions/{session}/evidence/{id}.md");
        let (path_a, path_b) = (
            entry(&session_a, &run_a.observation),
            entry(&session_b, &run_b.observation),
        );
        assert_ne!(path_a, path_b);
        let text_a = fs::read(a.join(&path_a)).unwrap();
        let text_b = fs::read(b.join(&path_b)).unwrap();
        for text in [&text_a, &text_b] {
            let text = String::from_utf8_lossy(text);
            assert!(
                text.contains(&format!("observed: {}", session_md::iso_time(SECOND))),
                "{text}"
            );
        }

        git_in(&a, &["add", "-A"]);
        git_in(&a, &["commit", "-q", "-m", "run a"]);
        git_in(&b, &["add", "-A"]);
        git_in(&b, &["commit", "-q", "-m", "run b"]);
        git_in(
            &a,
            &[
                "pull",
                "-q",
                "--no-rebase",
                "--no-edit",
                second.path().join("b").to_str().unwrap(),
                "b",
            ],
        );

        // Both entries survive byte for byte at their own paths, and still read current.
        assert_eq!(fs::read(a.join(&path_a)).unwrap(), text_a);
        assert_eq!(fs::read(a.join(&path_b)).unwrap(), text_b);
        let merged = evidence::load_all(&a).unwrap();
        assert_eq!(merged.len(), 2);
        let current = evidence::snapshot(&a);
        let observations = evidence::Reads::new(&a)
            .observations(&current, Some("local"))
            .unwrap();
        assert_eq!(observations.len(), 2);
        for observation in &observations {
            assert_eq!(
                observation["freshness"], "current-observation",
                "{}",
                observation["record"]["id"]
            );
        }
    }
}

#[cfg(test)]
mod usage_error_tests {
    use super::{Cli, usage_error_text};
    use clap::{CommandFactory, Parser};

    /// Every command path below `command`, with the command itself.
    fn commands(
        command: &clap::Command,
        path: Vec<String>,
        out: &mut Vec<(Vec<String>, clap::Command)>,
    ) {
        out.push((path.clone(), command.clone()));
        for sub in command.get_subcommands() {
            if sub.get_name() == "help" {
                continue;
            }
            let mut next = path.clone();
            next.push(sub.get_name().to_string());
            commands(sub, next, out);
        }
    }

    /// REQ-records-006 (#367): every value slot of every command, given a value holding a
    /// token and an escape sequence, and an unexpected argument holding them, gives a usage
    /// error that Chough prints without either. The walk covers the whole command tree, so
    /// a new command or option cannot bring the echo back.
    #[test]
    fn no_usage_error_shows_a_dirty_value() {
        let dirty = concat!(
            "q ghp_",
            "A1b2C3d4E5f6G7h8I9j0K1l2M3n4O5p6Q7r8",
            " \u{1b}[31me"
        );
        let mut root = Cli::command();
        root.build();
        let mut all = vec![];
        commands(&root, vec![], &mut all);
        let mut errors = 0;
        for (path, command) in &all {
            let mut trials: Vec<Vec<String>> = vec![];
            for arg in command.get_arguments() {
                if !arg.get_action().takes_values() {
                    continue;
                }
                let mut argv: Vec<String> = path.clone();
                if arg.is_positional() {
                    argv.push(dirty.to_string());
                } else if let Some(long) = arg.get_long() {
                    argv.push(format!("--{long}"));
                    argv.push(dirty.to_string());
                } else {
                    continue;
                }
                trials.push(argv);
            }
            let mut unexpected = path.clone();
            unexpected.push(format!("--{dirty}"));
            trials.push(unexpected);
            let mut stray = path.clone();
            stray.push(dirty.to_string());
            trials.push(stray);
            for argv in trials {
                let parsed = Cli::try_parse_from(
                    std::iter::once("chough".to_string()).chain(argv.iter().cloned()),
                );
                let Err(error) = parsed else {
                    continue;
                };
                if !error.use_stderr() {
                    continue;
                }
                errors += 1;
                let text = usage_error_text(&error);
                assert!(!text.contains("ghp_"), "{argv:?} showed the token: {text}");
                assert!(
                    !text.contains('\u{1b}'),
                    "{argv:?} printed the escape: {text:?}"
                );
            }
        }
        assert!(errors > 100, "only {errors} usage errors were checked");
    }
}
