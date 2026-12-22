//! Readiness before approval (REQ-cli-067, DRIVE-29).
//!
//! `chough change ready <id>` reads one change and prints every piece still missing.
//! It does not approve, check, or rewrite a tracked file. What the approval would
//! refuse comes from SpecSync's own dry run of it (#406), not a copy of its rules.

use anyhow::{Context, Result, bail};
use serde::Deserialize;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const SPECSYNC: &str = "specsync";
const INSTALL: &str = "cargo install --locked specsync@6.6.0";
const DELTA_DOMAIN: &[u8] = b"specsync.approved-delta.v1";
const BASE_DOMAIN: &[u8] = b"specsync.approved-delta-base.v1";
const HISTORY_LIMIT: usize = 200;
const LINE_LIMIT: usize = 1_000;
const PLAN_SECTIONS: [&str; 5] = [
    "approach",
    "out of scope",
    "steps",
    "risks",
    "constraints consulted",
];

struct Finding {
    text: String,
    fix: String,
}

struct Change {
    id: String,
    state: String,
    base_commit: String,
    affected_specs: Vec<String>,
    affected_paths: Vec<String>,
    no_spec_change: bool,
    selected_artifacts: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Operation {
    Added,
    Modified,
    Removed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Target {
    Requirement,
    SpecSection,
}

#[derive(Clone)]
struct Item {
    operation: Operation,
    target: Target,
    key: String,
    content: String,
}

#[derive(Deserialize)]
struct Ledger {
    #[serde(default)]
    approvals: Vec<Approval>,
}

#[derive(Deserialize)]
struct Approval {
    gate: String,
    #[serde(default)]
    approved_delta_digests: Option<BTreeMap<String, String>>,
    #[serde(default)]
    approved_delta_bases: Option<BTreeMap<String, String>>,
}

/// The definition approval `chough change ready` prints (#442), from the change's
/// ledger. The last definition record is the one SpecSync treats as effective when
/// none was sent back. None when the ledger names no definition approval.
fn approval_line(root: &Path, id: &str) -> Option<String> {
    let text = fs::read_to_string(change_dir(root, id).join("approvals.json")).ok()?;
    let value: Value = serde_json::from_str(&text).ok()?;
    let approval = value
        .get("approvals")?
        .as_array()?
        .iter()
        .rev()
        .find(|approval| approval.get("gate").and_then(Value::as_str) == Some("definition"))?;
    let name = approval
        .get("actor")
        .and_then(Value::as_str)
        .filter(|name| !name.is_empty())?;
    // The same words as `change::approval_basis`, read from the ledger. `pub(super)`
    // keeps that helper visible to the crate root only (D-015).
    let phrase = match approval.get("relayed_by").filter(|value| value.is_object()) {
        Some(relay) => {
            let recorder = relay
                .get("recorded_by")
                .and_then(Value::as_str)
                .filter(|name| !name.is_empty())?;
            format!("Approved by {name}, relayed by {recorder}")
        }
        None => format!("Approved by {name} (direct)"),
    };
    Some(phrase)
}

/// Print the readiness report and return 0 when it is empty, 1 when it is not.
pub(super) fn run(root: &Path, id: &str) -> Result<i32> {
    if !valid_id(id) || !change_dir(root, id).join("state.json").is_file() {
        let mut err = crate::records::Quiet(io::stderr().lock());
        // An invalid id is not shown as typed: it can hold anything (REQ-records-006).
        if valid_id(id) {
            writeln!(err, "no change `{id}` to read")?;
        } else {
            writeln!(err, "no change to read: that is not a valid change id")?;
        }
        writeln!(err, "Fix: `chough change status`")?;
        err.flush()?;
        return Ok(1);
    }
    let change = load(root, id)?;
    // REQ-cli-087 (fix-543): the requirement-ID registry refuses a collision before
    // the report is written, because a collision that reaches approval costs a
    // re-approval. The check is read-only: it saves nothing either way.
    if let Some(refusal) = req_id_refusal(root, id) {
        bail!("{refusal}");
    }
    let findings = collect(root, &change);
    let mut out = crate::records::Quiet(io::stdout().lock());
    writeln!(out, "chough change ready {}", change.id)?;
    // #442: the same fact next prints beside approval_valid.
    if let Some(line) = approval_line(root, &change.id) {
        writeln!(out, "{line}")?;
    }
    writeln!(out)?;
    if findings.is_empty() {
        writeln!(out, "Nothing is missing.")?;
    } else {
        for finding in &findings {
            writeln!(out, "- {}", finding.text)?;
            writeln!(out, "  Fix: `{}`", wrapped_fix(&finding.fix))?;
        }
        writeln!(out)?;
        let noun = if findings.len() == 1 {
            "finding"
        } else {
            "findings"
        };
        writeln!(out, "{} {noun}.", findings.len())?;
    }
    out.flush()?;
    Ok(if findings.is_empty() { 0 } else { 1 })
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && !id.contains('/')
        && !id.contains('\\')
        && !id.contains("..")
        && id.chars().all(|character| {
            character.is_ascii_alphanumeric() || character == '-' || character == '_'
        })
}

fn change_dir(root: &Path, id: &str) -> PathBuf {
    root.join(".specsync/changes").join(id)
}

fn load(root: &Path, id: &str) -> Result<Change> {
    let path = change_dir(root, id).join("state.json");
    let text = fs::read_to_string(&path).with_context(|| {
        format!(
            "could not read {}; run `chough change status`",
            path.display()
        )
    })?;
    let value: Value = serde_json::from_str(&text)
        .with_context(|| format!("could not read {id} as a change; run `chough change status`"))?;
    let strings = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_array)
            .map(|items| {
                items
                    .iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    };
    Ok(Change {
        id: id.to_string(),
        state: value
            .get("state")
            .and_then(Value::as_str)
            .unwrap_or("draft")
            .to_string(),
        base_commit: value
            .get("base_commit")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        affected_specs: strings("affected_specs"),
        affected_paths: strings("affected_paths"),
        no_spec_change: value
            .get("no_spec_change")
            .and_then(Value::as_bool)
            .unwrap_or(false),
        selected_artifacts: strings("selected_artifacts"),
    })
}

fn collect(root: &Path, change: &Change) -> Vec<Finding> {
    let mut findings = Vec::new();
    findings.extend(stale_findings(root, change));
    findings.extend(delta_findings(root, change));
    findings.extend(specsync_findings(root, change));
    findings.extend(case_findings(root, change));
    findings.extend(path_findings(root, change));
    findings.extend(companion_findings(root, change));
    findings.extend(artifact_findings(root, change));
    findings
}

fn stale_findings(root: &Path, change: &Change) -> Vec<Finding> {
    if change.no_spec_change {
        return Vec::new();
    }
    let Some((bases, bodies)) = recorded_bases(root, change) else {
        return Vec::new();
    };
    let mut findings = Vec::new();
    for module in &change.affected_specs {
        let path = change_dir(root, &change.id)
            .join("deltas")
            .join(format!("{module}.md"));
        let Ok(delta) = fs::read_to_string(&path) else {
            continue;
        };
        let Some(previous) = bodies.get(module) else {
            continue;
        };
        if delta_digest(module, &delta) != *previous {
            continue;
        }
        let Ok(items) = parse_delta(&delta) else {
            findings.push(Finding {
                text: format!("delta {module}.md cannot be read"),
                fix: format!("rewrite .specsync/changes/{}/deltas/{module}.md", change.id),
            });
            continue;
        };
        let (spec, requirements) = canonical_text(root, module);
        for item in items {
            if item.operation == Operation::Added || is_change_log(&item) {
                continue;
            }
            let key = base_key(module, &item);
            let Some(recorded) = bases.get(&key) else {
                continue;
            };
            if applied(&spec, &requirements, &item) {
                continue;
            }
            let current = block_digest(module, &spec, &requirements, &item);
            if current == *recorded {
                continue;
            }
            // #444: the commit holding the approved base text, when history still has
            // it. It doubles as the carry check's base and as the restore the finding
            // offers when the canonical edit was never approved wording.
            let relative = canonical_relative(root, module, item.target);
            let restore = recover_base(root, &relative, module, &item, recorded);
            if carried(restore.as_ref(), &item, &spec, &requirements) {
                continue;
            }
            let label = match item.target {
                Target::Requirement => item.key.clone(),
                Target::SpecSection => format!("section {}", item.key),
            };
            let rewrite = format!(
                "rewrite .specsync/changes/{}/deltas/{module}.md and then chough change ready {}",
                change.id, change.id
            );
            let fix = match &restore {
                Some((commit, _)) => format!(
                    "{rewrite}, or — when the canonical edit was never approved wording — restore the approved text: git checkout {commit} -- {relative} (then chough change ready {} again)",
                    change.id
                ),
                None => rewrite,
            };
            findings.push(Finding {
                text: format!("stale canonical text for {module} {label}"),
                fix,
            });
        }
    }
    findings
}

fn recorded_bases(
    root: &Path,
    change: &Change,
) -> Option<(BTreeMap<String, String>, BTreeMap<String, String>)> {
    let text = fs::read_to_string(change_dir(root, &change.id).join("approvals.json")).ok()?;
    let ledger: Ledger = serde_json::from_str(&text).ok()?;
    let approval = ledger
        .approvals
        .into_iter()
        .rev()
        .find(|approval| approval.gate == "definition")?;
    Some((
        approval.approved_delta_bases?,
        approval.approved_delta_digests?,
    ))
}

/// Whether the delta already carries the canonical move: the approved base text and the
/// current body three-way-keep the approved body. `restore` is the commit and base text
/// `recover_base` found (#444).
fn carried(
    restore: Option<&(String, String)>,
    item: &Item,
    spec: &str,
    requirements: &str,
) -> bool {
    let Some((_, old)) = restore else {
        return false;
    };
    let source = match item.target {
        Target::Requirement => requirements,
        Target::SpecSection => spec,
    };
    let current = block_body(source, item).unwrap_or_default();
    let approved = item
        .content
        .replace("\r\n", "\n")
        .trim_matches(['\n', ' ', '\t'])
        .to_string();
    three_way_keeps_body(old, &current, &approved)
}

/// The newest commit in the file's history whose block still digests as the approval
/// recorded, with that commit's base text, or None when no commit in `HISTORY_LIMIT`
/// holds it (#444).
fn recover_base(
    root: &Path,
    relative: &str,
    module: &str,
    item: &Item,
    recorded: &str,
) -> Option<(String, String)> {
    let limit = HISTORY_LIMIT.to_string();
    let log = git(
        root,
        &["log", "--format=%H", "-n", limit.as_str(), "--", relative],
    )
    .ok()?;
    if !log.status.success() {
        return None;
    }
    let commits = String::from_utf8_lossy(&log.stdout);
    for commit in commits
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
    {
        let object = format!("{commit}:./{relative}");
        let show = git(root, &["show", object.as_str()]).ok()?;
        if !show.status.success() {
            continue;
        }
        let text = String::from_utf8_lossy(&show.stdout).into_owned();
        let (spec, requirements) = match item.target {
            Target::Requirement => ("", text.as_str()),
            Target::SpecSection => (text.as_str(), ""),
        };
        if block_digest(module, spec, requirements, item) == recorded {
            let source = if spec.is_empty() { requirements } else { spec };
            return Some((
                commit.to_string(),
                block_body(source, item).unwrap_or_default(),
            ));
        }
    }
    None
}

fn specsync_findings(root: &Path, change: &Change) -> Vec<Finding> {
    let mut findings = match specsync(root, &["change", "show", &change.id, "--json"]) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return vec![Finding {
                text: "specsync cannot be started, so the approval, interview questions and undocumented exports were not checked".into(),
                fix: INSTALL.into(),
            }];
        }
        Err(_) => vec![Finding {
            text: format!("interview for {} could not be read", change.id),
            fix: "chough change status".into(),
        }],
        Ok(output) => questions_from(&change.id, &output),
    };
    findings.extend(approval_findings(root, change));
    findings.extend(export_findings(root, change));
    findings
}

/// What the definition approval would refuse, from SpecSync's own read-only dry run of
/// it (REQ-cli-067, #406, #307): one finding per refused check, in SpecSync's words.
/// A skipped check waits on a refused one, which is named, so it is not a finding.
fn approval_findings(root: &Path, change: &Change) -> Vec<Finding> {
    let unchecked = || Finding {
        text: "the approval could not be checked: this specsync gives no approval dry run".into(),
        fix: INSTALL.into(),
    };
    let Ok(output) = specsync(
        root,
        &["--json", "change", "approve", &change.id, "--dry-run"],
    ) else {
        return vec![unchecked()];
    };
    let Ok(report) = serde_json::from_slice::<Value>(&output.stdout) else {
        return vec![unchecked()];
    };
    let Some(checks) = report
        .get("checks")
        .and_then(Value::as_array)
        .filter(|_| report.get("dry_run").and_then(Value::as_bool) == Some(true))
    else {
        return vec![unchecked()];
    };
    checks
        .iter()
        .filter(|check| check.get("result").and_then(Value::as_str) == Some("refused"))
        .map(|check| {
            let name = check.get("check").and_then(Value::as_str).unwrap_or("an");
            let message = check.get("message").and_then(Value::as_str).unwrap_or("");
            Finding {
                text: format!(
                    "the approval's {} check refuses: {}",
                    crate::leaks::printable(name, true),
                    wrapped_fix(&crate::leaks::printable(message, true))
                ),
                // SpecSync's own fix is shown, never run: it may hold a placeholder.
                // CLI-3 (REQ-cli-076), #509 (DRIVE-21): raw specsync answer/approve
                // commands are rewritten to the chough wrappers so `change ready` never
                // recommends direct native writes.
                fix: match check.get("fix").and_then(Value::as_str) {
                    Some(fix) => wrapped_fix(&crate::leaks::printable(fix, true)),
                    None => format!("chough change ready {}", change.id),
                },
            }
        })
        .collect()
}

/// CLI-3 (REQ-cli-076), #509 (DRIVE-21), #530: rewrite any leading or embedded
/// `specsync change answer` / `approve` / `check` / `new` in SpecSync's findings and
/// Fix lines to the chough wrappers, and a full-prefix `ship` to `chough change
/// ship`, so `chough change ready` never recommends direct native writes. The
/// unwrapped `specsync change ship-status` step keeps its native name: Chough has no
/// wrapper for it (#530).
fn wrapped_fix(fix: &str) -> String {
    let mut out = fix.to_string();
    // The raw commands are built from the step names, so the scanner in
    // tests/optional.rs reads these lines as rewrites to the chough wrappers,
    // never as recommendations of the raw commands.
    for step in ["answer", "approve", "check", "new"] {
        out = out.replace(
            &format!("specsync change {step}"),
            &format!("chough change {step}"),
        );
    }
    wrap_ship(&out)
}

/// Replace each `specsync change ship` with `chough change ship` at a word boundary,
/// leaving `specsync change ship-status` — the unwrapped step (#530) — untouched.
fn wrap_ship(fix: &str) -> String {
    let needle = "specsync change ship";
    let mut out = String::with_capacity(fix.len());
    let mut from = 0;
    while let Some(at) = fix[from..].find(needle) {
        let start = from + at;
        let end = start + needle.len();
        out.push_str(&fix[from..start]);
        let boundary = match fix[end..].chars().next() {
            None => true,
            Some(c) => !c.is_ascii_alphanumeric(),
        };
        if boundary && !fix[end..].starts_with("-status") {
            out.push_str("chough change ship");
        } else {
            out.push_str(needle);
        }
        from = end;
    }
    out.push_str(&fix[from..]);
    out
}

/// CLI-3 (REQ-cli-076): a change that declares specs but holds no delta
/// file for one is named with the exact path and the heading grammar the delta parser
/// accepts. The module-set rule stays SpecSync's (its approval dry run names missing
/// and extra modules); this names the file a newcomer must write, so the schema is
/// never learned by trial and error. An empty delta file carries no delta either.
fn delta_findings(root: &Path, change: &Change) -> Vec<Finding> {
    if change.no_spec_change {
        return Vec::new();
    }
    change
        .affected_specs
        .iter()
        .filter(|module| {
            let path = change_dir(root, &change.id)
                .join("deltas")
                .join(format!("{module}.md"));
            !fs::read_to_string(&path).is_ok_and(|text| !text.trim().is_empty())
        })
        .map(|module| Finding {
            text: format!(
                "missing delta file .specsync/changes/{}/deltas/{module}.md for affected spec {module}",
                change.id
            ),
            fix: format!(
                "create .specsync/changes/{}/deltas/{module}.md with ## Added | ## Modified | ## Removed and ### REQUIREMENT <REQ-id> | ### SPEC SECTION <name>, then run chough change ready {}",
                change.id, change.id
            ),
        })
        .collect()
}

fn questions_from(id: &str, output: &Output) -> Vec<Finding> {
    let text = String::from_utf8_lossy(&output.stdout);
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return vec![Finding {
            text: format!("interview for {id} could not be read"),
            fix: "chough change status".into(),
        }];
    };
    let mut findings = Vec::new();
    for question in value
        .get("questions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        let Some(question_id) = question.get("id").and_then(Value::as_str) else {
            continue;
        };
        findings.push(Finding {
            text: format!("unanswered question {question_id}"),
            fix: format!("chough change answer {id} {question_id} \"<answer>\""),
        });
    }
    findings
}

fn export_findings(root: &Path, change: &Change) -> Vec<Finding> {
    let mut findings = Vec::new();
    for module in &change.affected_specs {
        let output = match specsync(root, &["check", "--spec", module, "--format", "json"]) {
            Ok(output) => output,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                findings.push(Finding {
                    text: "specsync cannot be started, so interview questions and undocumented exports were not read"
                        .into(),
                    fix: INSTALL.into(),
                });
                break;
            }
            Err(error) => {
                findings.push(Finding {
                    text: format!("specsync check --spec {module} could not be started ({error})"),
                    fix: format!("specsync check --spec {module} --format json"),
                });
                continue;
            }
        };
        let text = String::from_utf8_lossy(&output.stdout);
        let value: Value = match serde_json::from_str(&text) {
            Ok(value) => value,
            Err(_) => {
                findings.push(Finding {
                    text: format!("specsync check --spec {module} did not return JSON"),
                    fix: format!("specsync check --spec {module} --format json"),
                });
                continue;
            }
        };
        let warnings = value
            .get("warnings")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for warning in warnings {
            let Some(warning) = warning.as_str() else {
                continue;
            };
            let Some((symbol, file)) = export_warning(warning) else {
                continue;
            };
            if !change
                .affected_paths
                .iter()
                .any(|scope| covers(file, scope))
            {
                continue;
            }
            findings.push(Finding {
                text: format!("undocumented export '{symbol}' from {file}"),
                fix: format!("document {symbol} in specs/{module}/{module}.spec.md"),
            });
        }
    }
    findings
}

fn export_warning(warning: &str) -> Option<(&str, &str)> {
    // SpecSync 6.3.0 and 6.4.0 put the spec's path first: `specs/<m>/<m>.spec.md: Undocumented
    // export '<symbol>' from <file>`. The bare form is read too.
    let (spec, rest) = warning.split_once("Undocumented export '")?;
    if !(spec.is_empty() || spec.ends_with(": ")) {
        return None;
    }
    let (symbol, rest) = rest.split_once("' from ")?;
    let file = rest.trim();
    (!symbol.is_empty() && !file.is_empty()).then_some((symbol, file))
}

fn case_findings(root: &Path, change: &Change) -> Vec<Finding> {
    let changed = changed_files(root, &change.base_commit)
        .map(|listing| listing.files)
        .unwrap_or_default();
    let mut names = BTreeSet::new();
    if let Ok(entries) = fs::read_dir(root.join(".chough/cases")) {
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if !name.ends_with(".cases.toml") {
                continue;
            }
            let relative = format!(".chough/cases/{name}");
            let declared = change
                .affected_paths
                .iter()
                .any(|scope| covers(&relative, scope));
            if declared || changed.contains(&relative) {
                names.insert(relative);
            }
        }
    }
    let mut findings = Vec::new();
    for relative in names {
        let Ok(text) = fs::read_to_string(root.join(&relative)) else {
            continue;
        };
        let Ok(value) = toml::from_str::<toml::Value>(&text) else {
            findings.push(Finding {
                text: format!("{relative} cannot be read as cases"),
                fix: format!("rewrite {relative}"),
            });
            continue;
        };
        let module = value
            .get("module")
            .and_then(toml::Value::as_str)
            .unwrap_or("");
        let bound = module.replace('_', "-");
        let topic = case_topic(relative.rsplit('/').next().unwrap_or(&relative), module);
        let Some(cases) = value.get("case").and_then(toml::Value::as_array) else {
            continue;
        };
        for case in cases {
            let id = case
                .get("id")
                .and_then(toml::Value::as_str)
                .unwrap_or("case");
            let Some(requirements) = case.get("requirements").and_then(toml::Value::as_array)
            else {
                continue;
            };
            for requirement in requirements {
                let Some(requirement) = requirement.as_str() else {
                    continue;
                };
                let Some(owner) = requirement_owner(root, requirement) else {
                    continue;
                };
                if owner == bound {
                    continue;
                }
                findings.push(Finding {
                    text: format!("{id} links {requirement}, owned by {owner}"),
                    fix: format!("move {id} to .chough/cases/{owner}.{topic}.cases.toml"),
                });
            }
        }
    }
    findings
}

fn case_topic(file_name: &str, module: &str) -> String {
    let stem = file_name.trim_end_matches(".cases.toml");
    for candidate in [module, module.replace('_', "-").as_str()] {
        if let Some(topic) = stem.strip_prefix(&format!("{candidate}."))
            && !topic.is_empty()
        {
            return topic.to_string();
        }
    }
    "moved".into()
}

/// The module a `REQ-<module>-<n>` ID belongs to, resolved against the `specs/` folders
/// through [`crate::evidence::requirement_module`], so a case linking an underscore
/// module's hyphenated ID is not reported as a cross-module link (#483, #397). When no
/// `specs/` folder matches, falls back to the raw module parsed from `REQ-<module>-<n>`
/// so a case linking a nonexistent module's requirement is still flagged rather than
/// silently skipped. The returned module is spelled the way a cases file writes it:
/// hyphens throughout.
fn requirement_owner(root: &Path, id: &str) -> Option<String> {
    let rest = id.strip_prefix("REQ-")?;
    let (module, number) = rest.rsplit_once('-')?;
    if !(number.chars().all(|character| character.is_ascii_digit())
        && !number.is_empty()
        && !module.is_empty())
    {
        return None;
    }
    let owner = crate::evidence::requirement_module(root, id).unwrap_or_else(|| module.to_string());
    Some(owner.replace('_', "-"))
}

fn path_findings(root: &Path, change: &Change) -> Vec<Finding> {
    let changed = match changed_files(root, &change.base_commit) {
        Ok(listing) => {
            for note in &listing.notes {
                eprintln!("note: {note}");
            }
            listing.files
        }
        Err(Unlisted { text, fix }) => {
            return vec![Finding {
                text: format!(
                    "changed files since {} could not be listed: {text}",
                    change.base_commit
                ),
                fix,
            }];
        }
    };
    let ignored = ignored_prefixes(root);
    let workspace = format!(".specsync/changes/{}", change.id);
    let others = other_changes_scopes(root, &change.id);
    let outside: Vec<String> = changed
        .into_iter()
        .filter(|path| {
            !change
                .affected_paths
                .iter()
                .any(|scope| covers(path, scope))
        })
        .filter(|path| !ignored.iter().any(|prefix| covers(path, prefix)))
        .filter(|path| !covers(path, &workspace))
        .filter(|path| !others.iter().any(|scope| covers(path, scope)))
        .filter(|path| !specsync_own(path))
        .filter(|path| !chough_own(path))
        .collect();
    if outside.is_empty() {
        return Vec::new();
    }
    let mut declared = change.affected_paths.clone();
    for path in &outside {
        if !declared.iter().any(|scope| covers(path, scope)) {
            declared.push(path.clone());
        }
    }
    let list = declared.join(",");
    let fix = if change.state.eq_ignore_ascii_case("draft") {
        format!(
            "chough change answer {} affected_paths \"{list}\"",
            change.id
        )
    } else {
        format!(
            "specsync change send-back {} --actor <name> --reason \"{}\"",
            change.id,
            outside.join(",")
        )
    };
    outside
        .into_iter()
        .map(|path| Finding {
            text: format!("changed file {path} is outside the declared paths"),
            fix: fix.clone(),
        })
        .collect()
}

/// #511: pre-approval companion-path advisories so hidden companion files are declared
/// before approval rather than forcing a post-approval send-back.
fn companion_findings(root: &Path, change: &Change) -> Vec<Finding> {
    if !change.state.eq_ignore_ascii_case("draft") {
        return Vec::new();
    }
    let mut findings = Vec::new();
    findings.extend(skill_companion_findings(root, change));
    findings.extend(uncovered_src_findings(root, change));
    findings.extend(spec_split_findings(root, change));
    findings
}

const SKILL_COMPANIONS: [&str; 3] = [
    "src/skill.rs",
    "tests/fixtures/skill-releases/manifest.json",
    "tests/skill_releases.rs",
];

fn skill_companion_findings(root: &Path, change: &Change) -> Vec<Finding> {
    let touches_skill = change.affected_paths.iter().any(|entry| {
        let norm = entry.replace('\\', "/");
        let norm = norm.trim_end_matches('/');
        covers(norm, "skills/chough-workflow")
    });
    if !touches_skill {
        return Vec::new();
    }
    let missing: Vec<&str> = SKILL_COMPANIONS
        .into_iter()
        .filter(|companion| root.join(companion).is_file())
        .filter(|companion| {
            !change
                .affected_paths
                .iter()
                .any(|scope| covers(companion, scope))
        })
        .collect();
    if missing.is_empty() {
        return Vec::new();
    }
    let mut declared = change.affected_paths.clone();
    for path in &missing {
        declared.push((*path).to_string());
    }
    vec![Finding {
        text: format!(
            "affected_paths includes skills/chough-workflow/ without companion path(s): {}",
            missing.join(", ")
        ),
        fix: format!(
            "chough change answer {} affected_paths \"{}\"",
            change.id,
            declared.join(",")
        ),
    }]
}

fn uncovered_src_findings(root: &Path, change: &Change) -> Vec<Finding> {
    let Some(covered) = spec_covered_files(root) else {
        return Vec::new();
    };
    let mut findings = Vec::new();
    for entry in &change.affected_paths {
        let norm = entry.replace('\\', "/");
        if !(norm.starts_with("src/") && norm.ends_with(".rs")) {
            continue;
        }
        if covered.iter().any(|listed| covers(&norm, listed)) {
            continue;
        }
        findings.push(Finding {
            text: format!(
                "declared path {norm} is in no specs/*/*.spec.md files: list; specsync check --require-coverage 100 will require adding it to a spec's files:"
            ),
            fix: format!(
                "add {norm} to a specs/<module>/<module>.spec.md files: list and include that spec in affected_paths"
            ),
        });
    }
    findings
}

fn spec_covered_files(root: &Path) -> Option<Vec<String>> {
    let dir = root.join(specs_dir(root));
    let entries = fs::read_dir(dir).ok()?;
    let mut files = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_dir() {
            continue;
        }
        let Ok(children) = fs::read_dir(path) else {
            continue;
        };
        for child in children.flatten() {
            let child_path = child.path();
            let Some(name) = child_path.file_name().and_then(|name| name.to_str()) else {
                continue;
            };
            if !child_path.is_file() || !name.ends_with(".spec.md") {
                continue;
            }
            if let Ok(text) = fs::read_to_string(&child_path) {
                files.extend(frontmatter_files(&text));
            }
        }
    }
    (!files.is_empty()).then_some(files)
}

fn frontmatter_files(content: &str) -> Vec<String> {
    let Some(rest) = content
        .strip_prefix("---\n")
        .or_else(|| content.strip_prefix("---\r\n"))
    else {
        return Vec::new();
    };
    let Some(end) = rest.find("\n---").or_else(|| rest.find("\r\n---")) else {
        return Vec::new();
    };
    let frontmatter = &rest[..end];
    let mut files = Vec::new();
    let mut in_files = false;
    for line in frontmatter.lines() {
        let trimmed = line.trim();
        if !in_files {
            if let Some(after) = trimmed.strip_prefix("files:") {
                let after = after.trim();
                if let Some(inline) = after.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                    for item in inline.split(',') {
                        let path = item.trim().trim_matches(['"', '\'']).replace('\\', "/");
                        if !path.is_empty() {
                            files.push(path);
                        }
                    }
                } else if after.is_empty() {
                    in_files = true;
                }
            }
            continue;
        }
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some(item) = trimmed.strip_prefix("- ") {
            let path = item.trim().trim_matches(['"', '\'']).replace('\\', "/");
            if !path.is_empty() {
                files.push(path);
            }
        } else if !line.starts_with([' ', '\t']) {
            in_files = false;
        }
    }
    files
}

fn spec_split_findings(root: &Path, change: &Change) -> Vec<Finding> {
    if change.no_spec_change {
        return Vec::new();
    }
    let spec_split_path = root.join("tests/spec_split.rs");
    if !spec_split_path.is_file() {
        return Vec::new();
    }
    if change
        .affected_paths
        .iter()
        .any(|scope| covers("tests/spec_split.rs", scope))
    {
        return Vec::new();
    }
    let Ok(spec_split_text) = fs::read_to_string(&spec_split_path) else {
        return Vec::new();
    };
    let mut matched = BTreeSet::new();
    for module in &change.affected_specs {
        let path = change_dir(root, &change.id)
            .join("deltas")
            .join(format!("{module}.md"));
        let Ok(delta) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(items) = parse_delta(&delta) else {
            continue;
        };
        for item in items {
            if item.target == Target::Requirement
                && matches!(item.operation, Operation::Modified | Operation::Removed)
                && spec_split_text.contains(&format!("\"{}\"", item.key))
            {
                matched.insert(item.key);
            }
        }
    }
    if matched.is_empty() {
        return Vec::new();
    }
    let mut declared = change.affected_paths.clone();
    declared.push("tests/spec_split.rs".into());
    vec![Finding {
        text: format!(
            "delta modifies {} mentioned in tests/spec_split.rs; tests/spec_split.rs is not in affected_paths and will need its digest updated",
            matched.into_iter().collect::<Vec<_>>().join(", ")
        ),
        fix: format!(
            "chough change answer {} affected_paths \"{}\"",
            change.id,
            declared.join(",")
        ),
    }]
}

/// SpecSync's own files (#406), exempt unconditionally since
/// REQ-cli-ready-bootstrap-1: the first change's records commit tracks them
/// mid-change, so a tracking condition re-flagged them and grew the fix line. SpecSync
/// 6.4.x's own `init` and `change adopt` baseline writes join them (live dogfood,
/// 2026-12-17): flagging them pushed the baseline into every first change's
/// affected_paths fix line.
const SPECSYNC_OWN: [&str; 8] = [
    ".specsync/change.lock",
    ".specsync/workflow-v2-baseline.json",
    ".specsync/config.toml",
    ".specsync/sdd.json",
    ".specsync/version",
    ".specsync/bootstrap.json",
    ".specsync/adoption-report.json",
    ".specsync/.gitignore",
];

/// Folders SpecSync's `init` and `change adopt` write under `.specsync/` (#444-era
/// dogfood): the adoption archive and the lifecycle states are SpecSync's own, never a
/// change's product surface.
const SPECSYNC_OWN_PREFIXES: [&str; 2] = [".specsync/archive/", ".specsync/lifecycle/"];

/// Chough's own bootstrap surface (REQ-cli-ready-bootstrap-1): what `chough init` and
/// the lifecycle write, never a change's product surface. The dogfood runs of
/// 2026-12-14 hit the gap end to end — on a fresh init every one of these reported as
/// outside the declared paths, and the ready() fix line grew on each retry. Prefixes:
/// a path under one of these is exempt whether untracked or newly tracked since the
/// change's base.
const CHOUGH_OWN_PREFIXES: [&str; 6] = [
    ".agents/",
    ".chough/",
    "hi/",
    "knowledge/",
    "INTENT.md",
    ".gitattributes",
];

fn chough_own(path: &str) -> bool {
    CHOUGH_OWN_PREFIXES.iter().any(|prefix| {
        if prefix.ends_with('/') {
            path.starts_with(prefix)
        } else {
            path == *prefix
        }
    })
}

fn specsync_own(path: &str) -> bool {
    // REQ-cli-ready-bootstrap-1: exempt whether untracked or tracked — the records
    // commit of the first change tracks both mid-change, and flagging them after that
    // commit is the growth loop the dogfood runs hit. They are SpecSync's own writes.
    SPECSYNC_OWN.contains(&path)
        || SPECSYNC_OWN_PREFIXES
            .iter()
            .any(|prefix| path.starts_with(prefix))
}

/// What the other active changes hold (#406): each one's own folder under
/// `.specsync/changes/` and each of its affected paths, but for one that covers the whole
/// project (`.`), which shows no file is that change's work (Leif's "A", the tester's
/// NFTMix case). Their work is theirs.
fn other_changes_scopes(root: &Path, id: &str) -> Vec<String> {
    let Ok(entries) = fs::read_dir(root.join(".specsync/changes")) else {
        return Vec::new();
    };
    let mut scopes = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == id || !valid_id(&name) || !entry.path().join("state.json").is_file() {
            continue;
        }
        let Ok(other) = load(root, &name) else {
            continue;
        };
        scopes.push(format!(".specsync/changes/{name}"));
        scopes.extend(
            other
                .affected_paths
                .into_iter()
                .filter(|scope| !whole_project(scope)),
        );
    }
    scopes
}

/// Whether a declared path covers the whole project, as `.` or `./` does.
fn whole_project(scope: &str) -> bool {
    scope.replace('\\', "/").trim_end_matches('/') == "."
}

fn ignored_prefixes(root: &Path) -> Vec<String> {
    let Ok(text) = fs::read_to_string(root.join(".specsync/sdd.json")) else {
        return Vec::new();
    };
    let Ok(value) = serde_json::from_str::<Value>(&text) else {
        return Vec::new();
    };
    value
        .get("verification_ignored_paths")
        .and_then(Value::as_array)
        .map(|entries| {
            entries
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// The files that are the change's own work, and what the report says about how it
/// counted them (REQ-cli-067).
struct Listing {
    files: BTreeSet<String>,
    notes: Vec<String>,
}

/// Why the changed files could not be listed, and the one command that fixes it.
struct Unlisted {
    text: String,
    fix: String,
}

/// The output of a Git command that must succeed, or what it said, never shown raw.
fn git_out(root: &Path, args: &[&str]) -> Option<Vec<u8>> {
    let output = git(root, args).ok()?;
    output.status.success().then_some(output.stdout)
}

/// One line of a Git command's output, trimmed.
fn git_line(root: &Path, args: &[&str]) -> Option<String> {
    git_out(root, args)
        .map(|out| String::from_utf8_lossy(&out).trim().to_string())
        .filter(|line| !line.is_empty())
}

/// Whether `rev` names a commit in the repository.
fn has_commit(root: &Path, rev: &str) -> bool {
    git_out(root, &["cat-file", "-e", &format!("{rev}^{{commit}}")]).is_some()
}

/// The default branch the report compares with (REQ-cli-067, #406, as spec-sync #1081
/// settled it): the remote-tracking branch `refs/remotes/origin/HEAD` names, unless it
/// names no existing ref or the branch HEAD is on, by the same name or as its upstream;
/// then `refs/remotes/origin/main`; a local `main` only when there is no remote at all.
fn default_branch(root: &Path) -> Option<String> {
    let on = git_line(root, &["symbolic-ref", "-q", "--short", "HEAD"]);
    let upstream = git_line(
        root,
        &["rev-parse", "-q", "--symbolic-full-name", "@{upstream}"],
    );
    if let Some(target) = git_line(root, &["symbolic-ref", "-q", "refs/remotes/origin/HEAD"])
        && has_commit(root, &target)
        && on
            .as_ref()
            .is_none_or(|branch| target != format!("refs/remotes/origin/{branch}"))
        && upstream.as_ref() != Some(&target)
    {
        return Some(target);
    }
    if has_commit(root, "refs/remotes/origin/main") {
        return Some("refs/remotes/origin/main".into());
    }
    let remotes = git_line(root, &["remote"]);
    if remotes.is_none() && has_commit(root, "refs/heads/main") {
        return Some("refs/heads/main".into());
    }
    None
}

/// Each of the project's paths in `rev`'s tree with its blob; in a project in a
/// subdirectory Git lists only its own files, named from it (REQ-cli-093).
fn blobs(root: &Path, rev: &str) -> Option<BTreeMap<String, String>> {
    let out = git_out(root, &["ls-tree", "-r", "-z", rev])?;
    Some(
        out.split(|byte| *byte == 0)
            .filter_map(|entry| {
                let entry = String::from_utf8_lossy(entry);
                let (meta, path) = entry.split_once('\t')?;
                let blob = meta.split_whitespace().nth(2)?;
                Some((path.replace('\\', "/"), blob.to_string()))
            })
            .collect(),
    )
}

fn changed_files(root: &Path, base: &str) -> Result<Listing, Unlisted> {
    if base.is_empty() {
        return Err(Unlisted {
            text: "the change records no base commit".into(),
            fix: "chough change status".into(),
        });
    }
    let mut notes = vec![];
    let shallow =
        git_line(root, &["rev-parse", "--is-shallow-repository"]).as_deref() == Some("true");
    let default = default_branch(root);
    let merge_base = default
        .as_ref()
        .and_then(|branch| git_line(root, &["merge-base", "HEAD", branch]));
    // #406: a base the repository lacks, as after a squash merge removed it, is said
    // plainly, and the change's work is counted from HEAD's merge base with the default
    // branch; with neither, there is nothing to count from.
    let base = if has_commit(root, base) {
        base.to_string()
    } else if let Some(merge_base) = &merge_base {
        notes.push(format!(
            "the change's base commit {base} is not in this repository, as after a squash merge removed it, so its work is counted from HEAD's merge base with {} ({})",
            default.as_deref().unwrap_or_default(),
            &merge_base[..merge_base.len().min(12)]
        ));
        merge_base.clone()
    } else {
        let (why, fix) = if shallow {
            (
                "this shallow clone does not hold it or a merge base with the default branch",
                "git fetch --unshallow",
            )
        } else if default.is_some() {
            (
                "HEAD has no merge base with the default branch",
                "chough change status",
            )
        } else {
            (
                "there is no default branch to count from",
                "chough change status",
            )
        };
        return Err(Unlisted {
            text: format!("the change's base commit is not in this repository, and {why}"),
            fix: fix.into(),
        });
    };
    let run = |args: &[&str]| -> Result<BTreeSet<String>, Unlisted> {
        git_out(root, args)
            .map(|out| names(&out))
            .ok_or_else(|| Unlisted {
                text: format!("`git {}` failed", args.first().copied().unwrap_or_default()),
                fix: "chough change status".into(),
            })
    };
    // What differs from the base now, committed or not. `--relative` keeps to the
    // project's own files, named from it, as the declared paths are (REQ-cli-093).
    let differs = run(&[
        "diff",
        "--relative",
        "--name-only",
        "-z",
        "--no-renames",
        &base,
    ])?;
    // #363: only the change's own work counts. A file that a merge from another branch
    // brought in differs from the base too, but no commit of this branch's own line
    // touched it, so it is left out; a file changed and not committed yet is the
    // change's own.
    let range = format!("{base}..HEAD");
    let own = run(&[
        "log",
        "--first-parent",
        // For a merge commit, the combined diff: only the files its result changes
        // against every parent, such as a resolution's own edit, and none that came
        // from the other branch unchanged.
        "-c",
        "--name-only",
        "--no-renames",
        "-z",
        "--format=",
        &range,
    ])?;
    // Git's combined diff takes no `--relative`: it names every file from the top level.
    let prefix = crate::records::repository_prefix(root);
    let own: BTreeSet<String> = own
        .iter()
        .map(|path| crate::records::from_project(&prefix, path))
        .collect();
    let uncommitted = run(&[
        "diff",
        "--relative",
        "--name-only",
        "-z",
        "--no-renames",
        "HEAD",
    ])?;
    let untracked = run(&["ls-files", "-z", "--others", "--exclude-standard"])?;
    // #406: a committed file whose content at HEAD is the default branch's, at its tip or
    // at HEAD's merge base with it, came from a rebase onto it or a squash merge of it,
    // and is not the change's own. Never while HEAD is on the default branch or its tip
    // is HEAD, so work done on the default branch itself is still counted.
    let mut theirs: Vec<BTreeMap<String, String>> = vec![];
    if let Some(branch) = &default {
        let head = git_line(root, &["rev-parse", "HEAD"]);
        let tip = git_line(root, &["rev-parse", branch]);
        let on = git_line(root, &["symbolic-ref", "-q", "HEAD"]);
        let on_default = on.as_deref() == Some(branch.as_str())
            || on.as_deref().is_some_and(|on| {
                on.strip_prefix("refs/heads/").is_some_and(|name| {
                    branch.ends_with(&format!("/{name}"))
                        && branch.starts_with("refs/remotes/origin/")
                })
            })
            || (head.is_some() && head == tip);
        if !on_default {
            theirs.extend(blobs(root, branch));
            match &merge_base {
                Some(merge_base) => theirs.extend(blobs(root, merge_base)),
                None => notes.push(format!(
                    "HEAD's merge base with {branch} could not be computed, as in a shallow clone, so only its tip is compared"
                )),
            }
        }
    }
    let at_head = if theirs.is_empty() {
        None
    } else {
        blobs(root, "HEAD")
    };
    let mut files: BTreeSet<String> = differs
        .into_iter()
        .filter(|path| uncommitted.contains(path) || own.contains(path))
        .filter(|path| {
            uncommitted.contains(path)
                || at_head
                    .as_ref()
                    .is_none_or(|head| !theirs.iter().any(|tree| tree.get(path) == head.get(path)))
        })
        .collect();
    files.extend(untracked);
    Ok(Listing { files, notes })
}

fn names(bytes: &[u8]) -> BTreeSet<String> {
    bytes
        .split(|byte| *byte == 0)
        .filter(|name| !name.is_empty())
        .map(|name| String::from_utf8_lossy(name).replace('\\', "/"))
        .collect()
}

fn covers(path: &str, scope: &str) -> bool {
    let scope = scope.replace('\\', "/");
    let scope = scope.trim_end_matches('/');
    if scope.is_empty() || scope == "." {
        return scope == ".";
    }
    path == scope
        || path
            .strip_prefix(scope)
            .is_some_and(|rest| rest.starts_with('/'))
}

fn artifact_findings(root: &Path, change: &Change) -> Vec<Finding> {
    let mut findings = Vec::new();
    for artifact in &change.selected_artifacts {
        let relative = format!(".specsync/changes/{}/{artifact}.md", change.id);
        let text = fs::read_to_string(root.join(&relative)).unwrap_or_default();
        if incomplete(&text) {
            findings.push(Finding {
                text: format!("{relative} is still a TODO placeholder"),
                fix: format!("complete {relative}"),
            });
        }
        if artifact == "plan" {
            for section in missing_plan_sections(&text) {
                findings.push(Finding {
                    text: format!("{relative} is missing {section}"),
                    fix: format!("complete {relative}"),
                });
            }
        }
    }
    findings
}

fn incomplete(content: &str) -> bool {
    if content.contains("<!-- TODO") {
        return true;
    }
    let body = strip_frontmatter(content);
    for line in body.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if !placeholder(line) {
            return false;
        }
    }
    true
}

fn placeholder(line: &str) -> bool {
    let mut text = line.trim();
    while let Some(stripped) = text.strip_prefix('#') {
        text = stripped.trim_start();
    }
    let lower = text.to_ascii_lowercase();
    lower == "todo"
        || lower.starts_with("todo:")
        || lower.starts_with("todo ")
        || lower == "[ ] todo"
        || lower.starts_with("- [ ] todo")
}

fn missing_plan_sections(content: &str) -> Vec<&'static str> {
    let body = strip_comments(&strip_frontmatter(content));
    let mut sections: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut current: Option<String> = None;
    let mut fence: Option<(char, usize)> = None;
    for line in body.lines() {
        if let Some((marker, length)) = fence {
            if let Some(mark) = fence_mark(line)
                && mark.0 == marker
                && mark.1 >= length
                && mark.2
            {
                fence = None;
            }
            continue;
        } else if let Some(mark) = fence_mark(line) {
            fence = Some((mark.0, mark.1));
            continue;
        }
        if let Some(title) = line.trim().strip_prefix("## ") {
            let key = title.trim().to_ascii_lowercase();
            if PLAN_SECTIONS.contains(&key.as_str()) {
                current = Some(key.clone());
                sections.entry(key).or_default();
            } else {
                current = None;
            }
            continue;
        }
        if let Some(key) = &current {
            sections
                .entry(key.clone())
                .or_default()
                .push(line.to_string());
        }
    }
    PLAN_SECTIONS
        .into_iter()
        .filter(|title| {
            sections.get(*title).is_none_or(|lines| {
                !lines.iter().any(|line| {
                    let line = line.trim();
                    !line.is_empty()
                        && !line.starts_with("<!--")
                        && !line.starts_with('#')
                        && !placeholder(line)
                })
            })
        })
        .collect()
}

/// A CommonMark fence: marker, length, and whether only whitespace follows it.
fn fence_mark(line: &str) -> Option<(char, usize, bool)> {
    let indent = line
        .chars()
        .take_while(|character| *character == ' ')
        .count();
    if indent > 3 {
        return None;
    }
    let rest = &line[indent..];
    let marker = rest.chars().next()?;
    if !matches!(marker, '`' | '~') {
        return None;
    }
    let length = rest
        .chars()
        .take_while(|character| *character == marker)
        .count();
    if length < 3 {
        return None;
    }
    Some((marker, length, rest[length..].trim().is_empty()))
}

fn strip_frontmatter(content: &str) -> String {
    let Some(rest) = content
        .strip_prefix("---\n")
        .or_else(|| content.strip_prefix("---\r\n"))
    else {
        return content.to_string();
    };
    if let Some(end) = rest.find("\n---\n").or_else(|| rest.find("\n---\r\n")) {
        rest[end + 1..]
            .trim_start_matches('-')
            .trim_start_matches('\r')
            .trim_start_matches('\n')
            .to_string()
    } else {
        content.to_string()
    }
}

fn strip_comments(content: &str) -> String {
    let mut kept = String::new();
    let mut rest = content;
    while let Some(start) = rest.find("<!--") {
        kept.push_str(&rest[..start]);
        rest = &rest[start + 4..];
        if let Some(end) = rest.find("-->") {
            rest = &rest[end + 3..];
        } else {
            rest = "";
        }
    }
    kept.push_str(rest);
    kept
}

fn specsync(root: &Path, args: &[&str]) -> io::Result<Output> {
    let mut command = Command::new(SPECSYNC);
    command.args(args).current_dir(root);
    crate::records::run_owned(&mut command, None)
}

fn git(root: &Path, args: &[&str]) -> io::Result<Output> {
    let mut command = Command::new("git");
    command.arg("-C").arg(root).args(args);
    crate::records::run_owned(&mut command, None)
}

fn canonical_text(root: &Path, module: &str) -> (String, String) {
    let dir = root.join(specs_dir(root)).join(module);
    let read = |path: PathBuf| fs::read_to_string(path).unwrap_or_default();
    (
        read(dir.join(format!("{module}.spec.md"))),
        read(dir.join("requirements.md")),
    )
}

fn canonical_relative(root: &Path, module: &str, target: Target) -> String {
    let dir = format!("{}/{module}", specs_dir(root));
    match target {
        Target::Requirement => format!("{dir}/requirements.md"),
        Target::SpecSection => format!("{dir}/{module}.spec.md"),
    }
}

fn specs_dir(root: &Path) -> String {
    let Ok(text) = fs::read_to_string(root.join(".specsync/config.toml")) else {
        return "specs".into();
    };
    for line in text.lines() {
        let line = line.trim();
        let Some(value) = line.strip_prefix("specs_dir") else {
            continue;
        };
        let value = value
            .trim()
            .trim_start_matches('=')
            .trim()
            .trim_matches(['"', '\'']);
        if !value.is_empty() {
            return value.to_string();
        }
    }
    "specs".into()
}

fn applied(spec: &str, requirements: &str, item: &Item) -> bool {
    let (source, prefix) = match item.target {
        Target::Requirement => (requirements, "### "),
        Target::SpecSection => (spec, "## "),
    };
    let heading = format!("{prefix}{}", item.key);
    match block_range(source, &heading, prefix_level(prefix)) {
        None => item.operation == Operation::Removed,
        Some(range) => {
            item.operation != Operation::Removed
                && block_matches(&source[range], &heading, &item.content)
        }
    }
}

fn is_change_log(item: &Item) -> bool {
    item.target == Target::SpecSection && item.key == "Change Log"
}

fn block_matches(existing: &str, heading: &str, content: &str) -> bool {
    let existing = normalize(existing);
    let (header, body) = existing.split_once('\n').unwrap_or((&existing, ""));
    heading_matches(header, &normalize(heading)) && normalize(body) == normalize(content)
}

fn normalize(value: &str) -> String {
    value
        .replace("\r\n", "\n")
        .trim_matches(['\n', ' ', '\t'])
        .to_string()
}

fn block_body(source: &str, item: &Item) -> Option<String> {
    let prefix = match item.target {
        Target::Requirement => "### ",
        Target::SpecSection => "## ",
    };
    let heading = format!("{prefix}{}", item.key);
    let range = block_range(source, &heading, prefix_level(prefix))?;
    let body = source[range].split_once('\n').map_or("", |(_, rest)| rest);
    Some(body.trim_matches(['\n', ' ', '\t']).to_string())
}

fn heading_matches(line: &str, heading: &str) -> bool {
    if line.trim_end() == heading {
        return true;
    }
    let Some(key) = heading.strip_prefix("### ") else {
        return false;
    };
    requirement_id(line) == Some(key)
}

fn requirement_id(line: &str) -> Option<&str> {
    let indent = line
        .chars()
        .take_while(|character| *character == ' ')
        .count();
    if indent > 3 {
        return None;
    }
    let rest = line[indent..].strip_prefix("### ")?.trim();
    let token = rest.split_whitespace().next().unwrap_or(rest);
    let token = token.trim_matches(|character: char| {
        matches!(character, ':' | ',' | '.' | ';' | ')' | '(' | ']' | '[')
    });
    let mut parts = token.split('-');
    if parts.next() != Some("REQ") {
        return None;
    }
    let module = parts.next()?;
    if module.is_empty()
        || !module
            .chars()
            .all(|character| character.is_ascii_alphanumeric())
    {
        return None;
    }
    let rest: Vec<&str> = parts.collect();
    let last = *rest.last()?;
    (rest.iter().all(|part| {
        !part.is_empty()
            && part
                .chars()
                .all(|character| character.is_ascii_alphanumeric())
    }) && last.chars().all(|character| character.is_ascii_digit()))
    .then_some(token)
}

fn block_range(source: &str, heading: &str, level: usize) -> Option<Range<usize>> {
    let mut lines = Vec::new();
    let mut offset = 0;
    for raw in source.split_inclusive('\n') {
        let line = raw.strip_suffix('\n').unwrap_or(raw);
        let line = line.strip_suffix('\r').unwrap_or(line);
        lines.push((offset, line.to_string()));
        offset += raw.len();
    }
    let start = lines
        .iter()
        .position(|(_, line)| heading_matches(line, heading))?;
    let end = lines
        .iter()
        .skip(start + 1)
        .find(|(_, line)| heading_level(line).is_some_and(|found| found <= level))
        .map_or(source.len(), |(next, _)| *next);
    Some(lines[start].0..end)
}

fn prefix_level(prefix: &str) -> usize {
    prefix
        .chars()
        .take_while(|character| *character == '#')
        .count()
}

fn heading_level(line: &str) -> Option<usize> {
    let indent = line
        .chars()
        .take_while(|character| *character == ' ')
        .count();
    if indent > 3 {
        return None;
    }
    let line = &line[indent..];
    let level = line
        .chars()
        .take_while(|character| *character == '#')
        .count();
    if level == 0 || line.as_bytes().get(level) != Some(&b' ') {
        return None;
    }
    Some(level)
}

fn parse_delta(content: &str) -> Result<Vec<Item>, String> {
    let mut operation = None;
    let mut target = None;
    let mut key = String::new();
    let mut body = Vec::new();
    let mut items = Vec::new();
    let flush = |items: &mut Vec<Item>,
                 operation: Option<Operation>,
                 target: Option<Target>,
                 key: &str,
                 body: &mut Vec<String>| {
        if let (Some(operation), Some(target)) = (operation, target) {
            items.push(Item {
                operation,
                target,
                key: key.trim().to_string(),
                content: body.join("\n").trim().to_string(),
            });
        }
        body.clear();
    };
    for line in content.lines() {
        if let Some(header) = line.strip_prefix("## ") {
            flush(&mut items, operation, target, &key, &mut body);
            target = None;
            key.clear();
            operation = match header.trim().to_ascii_uppercase().as_str() {
                "ADDED" => Some(Operation::Added),
                "MODIFIED" => Some(Operation::Modified),
                "REMOVED" => Some(Operation::Removed),
                _ => {
                    return Err(format!("invalid delta operation heading `## {header}`"));
                }
            };
            continue;
        }
        if let Some(header) = line.strip_prefix("### ") {
            let parsed = strip_prefix_ignore_ascii(header, "REQUIREMENT ")
                .map(|value| (Target::Requirement, value))
                .or_else(|| {
                    strip_prefix_ignore_ascii(header, "SPEC SECTION ")
                        .map(|value| (Target::SpecSection, value))
                });
            if let Some((next_target, next_key)) = parsed {
                flush(&mut items, operation, target, &key, &mut body);
                target = Some(next_target);
                key = next_key.trim().to_string();
            } else if target.is_some() {
                body.push(line.to_string());
            } else {
                return Err(format!("invalid delta item heading `### {header}`"));
            }
            continue;
        }
        if target.is_some() {
            body.push(line.to_string());
        }
    }
    flush(&mut items, operation, target, &key, &mut body);
    if items.iter().any(|item| item.key.is_empty()) {
        return Err("semantic delta contains an item with an empty key".into());
    }
    Ok(items)
}

fn strip_prefix_ignore_ascii<'a>(value: &'a str, prefix: &str) -> Option<&'a str> {
    // `get` gives nothing for a value shorter than the prefix or cut inside a
    // character, where a plain slice would panic (the review of #311).
    let (head, rest) = (value.get(..prefix.len())?, value.get(prefix.len()..)?);
    head.eq_ignore_ascii_case(prefix).then_some(rest)
}

fn delta_digest(module: &str, body: &str) -> String {
    let mut digest = Framed::new(DELTA_DOMAIN);
    digest.frame(b"module", module.as_bytes());
    digest.frame(b"body", fold_crlf(body).as_bytes());
    digest.finish()
}

fn block_digest(module: &str, spec: &str, requirements: &str, item: &Item) -> String {
    let (source, prefix) = match item.target {
        Target::Requirement => (requirements, "### "),
        Target::SpecSection => (spec, "## "),
    };
    let heading = format!("{prefix}{}", item.key);
    let mut digest = Framed::new(BASE_DOMAIN);
    digest.frame(b"key", base_key(module, item).as_bytes());
    match block_range(source, &heading, prefix_level(prefix)) {
        None => digest.frame(b"absent", b""),
        Some(range) => {
            let block = fold_crlf(&source[range]);
            digest.frame(b"block", block.trim_matches(['\n', ' ', '\t']).as_bytes());
        }
    }
    digest.finish()
}

fn base_key(module: &str, item: &Item) -> String {
    let target = match item.target {
        Target::Requirement => "REQUIREMENT",
        Target::SpecSection => "SPEC SECTION",
    };
    format!("{module}: {target} {}", item.key)
}

fn fold_crlf(body: &str) -> std::borrow::Cow<'_, str> {
    if body.contains('\r') {
        std::borrow::Cow::Owned(body.replace("\r\n", "\n"))
    } else {
        std::borrow::Cow::Borrowed(body)
    }
}

struct Framed {
    hasher: Sha256,
}

impl Framed {
    fn new(domain: &[u8]) -> Self {
        let mut digest = Self {
            hasher: Sha256::new(),
        };
        digest.frame(b"domain", domain);
        digest
    }

    fn frame(&mut self, tag: &[u8], value: &[u8]) {
        self.hasher.update((tag.len() as u64).to_be_bytes());
        self.hasher.update(tag);
        self.hasher.update((value.len() as u64).to_be_bytes());
        self.hasher.update(value);
    }

    fn finish(self) -> String {
        format!("{:x}", self.hasher.finalize())
    }
}

fn three_way_keeps_body(base: &str, current: &str, approved: &str) -> bool {
    let base: Vec<&str> = base.lines().collect();
    let current: Vec<&str> = current.lines().collect();
    let approved: Vec<&str> = approved.lines().collect();
    if [base.len(), current.len(), approved.len()]
        .iter()
        .any(|lines| *lines > LINE_LIMIT)
    {
        return false;
    }
    let to_current = lcs(&base, &current);
    let to_approved = lcs(&base, &approved);
    let (mut b, mut c, mut a) = (0usize, 0usize, 0usize);
    loop {
        while b < base.len() && to_current[b] == Some(c) && to_approved[b] == Some(a) {
            b += 1;
            c += 1;
            a += 1;
        }
        if b == base.len() && c == current.len() && a == approved.len() {
            return true;
        }
        let next = (b..base.len()).find(|&index| {
            to_current[index].is_some_and(|line| line >= c)
                && to_approved[index].is_some_and(|line| line >= a)
        });
        let (base_end, current_end, approved_end) = match next {
            Some(index) => (
                index,
                to_current[index].unwrap_or(current.len()),
                to_approved[index].unwrap_or(approved.len()),
            ),
            None => (base.len(), current.len(), approved.len()),
        };
        let base_chunk = &base[b..base_end];
        let current_chunk = &current[c..current_end];
        let approved_chunk = &approved[a..approved_end];
        if current_chunk != base_chunk && current_chunk != approved_chunk {
            return false;
        }
        b = base_end;
        c = current_end;
        a = approved_end;
        if next.is_none() {
            return true;
        }
    }
}

fn lcs(left: &[&str], right: &[&str]) -> Vec<Option<usize>> {
    let (rows, columns) = (left.len(), right.len());
    let mut lengths = vec![0u32; (rows + 1) * (columns + 1)];
    let at = |row: usize, column: usize| row * (columns + 1) + column;
    for row in (0..rows).rev() {
        for column in (0..columns).rev() {
            lengths[at(row, column)] = if left[row] == right[column] {
                lengths[at(row + 1, column + 1)] + 1
            } else {
                lengths[at(row + 1, column)].max(lengths[at(row, column + 1)])
            };
        }
    }
    let mut map = vec![None; rows];
    let (mut row, mut column) = (0usize, 0usize);
    while row < rows && column < columns {
        if left[row] == right[column] {
            map[row] = Some(column);
            row += 1;
            column += 1;
        } else if lengths[at(row + 1, column)] >= lengths[at(row, column + 1)] {
            row += 1;
        } else {
            column += 1;
        }
    }
    map
}

/// REQ-cli-087 (fix-543): a new requirement id a change's delta proposes that
/// collides with another open change's claim, or with the tracked family maximum.
#[derive(Clone)]
pub(super) enum ReqIdConflict {
    /// Another open change's delta claims the same id; the claimant is named.
    Claimed { id: String, by: String },
    /// The id is at or below the tracked family maximum; the maximum is named.
    BelowMaximum { id: String, maximum: String },
}

impl ReqIdConflict {
    /// The refusal clause naming the colliding id and its conflict.
    fn clause(&self) -> String {
        match self {
            Self::Claimed { id, by } => {
                format!("requirement id {id} is already claimed by change {by}")
            }
            Self::BelowMaximum { id, maximum } => {
                format!("requirement id {id} is not above the tracked maximum {maximum}")
            }
        }
    }
}

/// REQ-cli-087 (fix-543): the cross-change requirement-ID registry. Each new
/// `REQ-<family>-<NNN>` a change's own deltas propose under `## Added` must be
/// (a) unclaimed by every other open change's deltas and (b) strictly above the
/// tracked family maximum read from the canonical specs and the history fragments,
/// with the change's own Added ids excluded from the maximum, so a materialized
/// delta still passes. A change that proposes no new requirement ids has nothing
/// to compare and passes untouched.
pub(super) fn req_id_conflicts(root: &Path, id: &str) -> Vec<ReqIdConflict> {
    let own = added_requirement_ids(root, id);
    if own.is_empty() {
        return Vec::new();
    }
    let claims = open_change_claims(root, id);
    let families: BTreeSet<String> = own
        .iter()
        .filter_map(|token| req_token(token))
        .map(|(family, _)| family)
        .collect();
    let mut maxima: BTreeMap<String, (u64, String)> = BTreeMap::new();
    for file in spec_files(root) {
        let Ok(text) = fs::read_to_string(&file) else {
            continue;
        };
        for (family, number, token) in req_tokens(&text) {
            if !families.contains(&family) || own.contains(&token) {
                continue;
            }
            if maxima.get(&family).is_none_or(|(seen, _)| number > *seen) {
                maxima.insert(family, (number, token));
            }
        }
    }
    let mut conflicts = Vec::new();
    for token in &own {
        let Some((family, number)) = req_token(token) else {
            continue;
        };
        if let Some(by) = claims.get(token) {
            conflicts.push(ReqIdConflict::Claimed {
                id: token.clone(),
                by: by.clone(),
            });
        } else if let Some((maximum, maximum_token)) = maxima.get(&family)
            && number <= *maximum
        {
            conflicts.push(ReqIdConflict::BelowMaximum {
                id: token.clone(),
                maximum: maximum_token.clone(),
            });
        }
    }
    conflicts
}

/// The refusal [`req_id_conflicts`] writes: every conflict named, and the
/// renumbering the author must do before approval rather than after.
pub(super) fn req_id_refusal(root: &Path, id: &str) -> Option<String> {
    let conflicts = req_id_conflicts(root, id);
    if conflicts.is_empty() {
        return None;
    }
    let clauses: Vec<String> = conflicts.iter().map(ReqIdConflict::clause).collect();
    Some(format!(
        "refused:req-id-registry: {}. Renumber the new requirement ids in .specsync/changes/{}/deltas/ above every open change's claims and the tracked family maximum, so the collision is fixed before approval rather than after, then run `chough change ready {id}` again.",
        clauses.join("; "),
        id
    ))
}

/// The new requirement ids a change's own deltas propose under `## Added`, as
/// `REQ-<family>-<NNN>` tokens, sorted and deduplicated. A delta file that cannot
/// be read or parsed proposes nothing here.
fn added_requirement_ids(root: &Path, id: &str) -> Vec<String> {
    let mut ids = Vec::new();
    for text in delta_texts(root.join(".specsync/changes").join(id).join("deltas")) {
        let Ok(items) = parse_delta(&text) else {
            continue;
        };
        for item in items {
            if item.operation == Operation::Added
                && item.target == Target::Requirement
                && req_token(&item.key).is_some()
            {
                ids.push(item.key.clone());
            }
        }
    }
    ids.sort();
    ids.dedup();
    ids
}

/// The requirement ids every other open change's deltas claim, by id, naming the
/// first change (in path order) that claims it. An open change is a folder under
/// `.specsync/changes/` with a `state.json`; archived changes are history, not
/// claims. A delta file that cannot be read or parsed claims nothing.
fn open_change_claims(root: &Path, except: &str) -> BTreeMap<String, String> {
    let mut claims: BTreeMap<String, String> = BTreeMap::new();
    let Ok(entries) = fs::read_dir(root.join(".specsync/changes")) else {
        return claims;
    };
    let mut changes: Vec<(String, PathBuf)> = entries
        .flatten()
        .map(|entry| {
            (
                entry.file_name().to_string_lossy().into_owned(),
                entry.path(),
            )
        })
        .filter(|(name, path)| {
            name != except && valid_id(name) && path.is_dir() && path.join("state.json").is_file()
        })
        .collect();
    changes.sort();
    for (name, path) in changes {
        for text in delta_texts(path.join("deltas")) {
            let Ok(items) = parse_delta(&text) else {
                continue;
            };
            for item in items {
                if item.target == Target::Requirement && req_token(&item.key).is_some() {
                    claims
                        .entry(item.key.clone())
                        .or_insert_with(|| name.clone());
                }
            }
        }
    }
    claims
}

/// Every `.md` file under `dir`, in path order, with its text.
fn delta_texts(dir: PathBuf) -> impl Iterator<Item = String> {
    let mut files: Vec<PathBuf> = fs::read_dir(&dir)
        .map(|entries| {
            entries
                .flatten()
                .map(|entry| entry.path())
                .filter(|path| path.is_file() && path.extension().is_some_and(|ext| ext == "md"))
                .collect()
        })
        .unwrap_or_default();
    files.sort();
    files
        .into_iter()
        .filter_map(|path| fs::read_to_string(&path).ok())
}

/// Every markdown file under the project's specs directory, in path order: the
/// canonical specs and the history fragments the tracked maximum reads.
fn spec_files(root: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut stack = vec![root.join(specs_dir(root))];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        let mut entries: Vec<_> = entries.flatten().collect();
        entries.sort_by_key(|entry| entry.file_name());
        for entry in entries {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|ext| ext == "md") {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

/// A `REQ-<family>-<number>` token split into its family and allocation number;
/// None for anything else, a dotted family included.
fn req_token(token: &str) -> Option<(String, u64)> {
    let rest = token.strip_prefix("REQ-")?;
    let (family, number) = rest.rsplit_once('-')?;
    if family.is_empty()
        || !family
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '.')
    {
        return None;
    }
    if number.is_empty() || !number.chars().all(|character| character.is_ascii_digit()) {
        return None;
    }
    Some((family.to_string(), number.parse().ok()?))
}

/// Every `REQ-<family>-<number>` token in a text, as (family, number, token), in
/// the order they appear. A token needs a non-token character on each side, so
/// `REQ-cli-0870` reads as one token and `XREQ-cli-1` as none; a sentence-ending
/// dot ends a token without being part of it.
fn req_tokens(text: &str) -> impl Iterator<Item = (String, u64, String)> + '_ {
    let mut found = Vec::new();
    let bytes = text.as_bytes();
    let mut start = 0;
    while let Some(offset) = text[start..].find("REQ-") {
        let at = start + offset;
        start = at + 4;
        let preceded = at > 0
            && (bytes[at - 1].is_ascii_alphanumeric()
                || bytes[at - 1] == b'.'
                || bytes[at - 1] == b'-');
        if preceded {
            continue;
        }
        let rest = &text[at + 4..];
        let family_len = rest
            .chars()
            .take_while(|character| character.is_ascii_alphanumeric() || *character == '.')
            .count();
        let Some(after_family) = rest[family_len..].strip_prefix('-') else {
            continue;
        };
        let number_len = after_family
            .chars()
            .take_while(|character| character.is_ascii_digit())
            .count();
        if number_len == 0 {
            continue;
        }
        let token = format!(
            "REQ-{}-{}",
            &rest[..family_len],
            &after_family[..number_len]
        );
        let Some((family, number)) = req_token(&token) else {
            continue;
        };
        let continues = after_family[number_len..]
            .starts_with(|character: char| character.is_ascii_alphanumeric() || character == '-');
        if !continues {
            found.push((family, number, token));
        }
    }
    found.into_iter()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The review of #311: a heading shorter than the prefix, or one whose text is cut
    /// inside a character at the prefix's length, is no match and never a panic.
    #[test]
    fn a_short_or_multi_byte_heading_is_no_prefix_match() {
        assert_eq!(strip_prefix_ignore_ascii("Notes", "REQUIREMENT "), None);
        assert_eq!(strip_prefix_ignore_ascii("", "REQUIREMENT "), None);
        // 12 bytes in, this text is inside a two-byte character.
        assert_eq!(
            strip_prefix_ignore_ascii("Ünïcödé notes", "REQUIREMENT "),
            None
        );
        assert_eq!(
            strip_prefix_ignore_ascii("Übersicht", "SPEC SECTION "),
            None
        );
        assert_eq!(
            strip_prefix_ignore_ascii("requirement REQ-cli-001", "REQUIREMENT "),
            Some("REQ-cli-001")
        );
        assert_eq!(
            strip_prefix_ignore_ascii("REQUIREMENT Ünïcödé", "REQUIREMENT "),
            Some("Ünïcödé")
        );
    }

    /// The tester's finding on #311: the warning as SpecSync 6.3.0 and 6.4.0 print it, with the
    /// spec's path first, and its count line, which is not an export.
    #[test]
    fn an_export_warning_is_read_as_specsync_prints_it() {
        assert_eq!(
            export_warning(
                "specs/auth/auth.spec.md: Undocumented export 'logout' from src/auth.rs"
            ),
            Some(("logout", "src/auth.rs"))
        );
        assert_eq!(
            export_warning("Undocumented export 'logout' from src/auth.rs"),
            Some(("logout", "src/auth.rs"))
        );
        assert_eq!(
            export_warning("specs/auth/auth.spec.md: 1/2 exports documented"),
            None
        );
        assert_eq!(
            export_warning("a note that quotes Undocumented export 'x' from y"),
            None
        );
    }

    #[test]
    fn the_framed_delta_digest_matches_specsyncs_construction() {
        let body = "## MODIFIED\n\n### REQUIREMENT REQ-cli-001\n\nOld line.\n";
        assert_eq!(
            delta_digest("cli", body),
            "26e8d49573f595e176975eb425d1e937808a08a86943633e66461a0d56cc9b07"
        );
        let requirements = "### REQ-cli-001\n\nOld line.\n";
        let item = Item {
            operation: Operation::Modified,
            target: Target::Requirement,
            key: "REQ-cli-001".into(),
            content: "Old line.".into(),
        };
        assert_eq!(
            block_digest("cli", "", requirements, &item),
            "1d58afd5faaa83ca253b19d8f3031eeb35e76ba2aa45c824f15fd062300aaf34"
        );
    }

    #[test]
    fn a_body_that_already_holds_the_canonical_insertion_is_carried() {
        assert!(three_way_keeps_body(
            "alpha\ntail",
            "alpha\ngamma\ntail",
            "alpha\ngamma\ntail\nbeta"
        ));
        assert!(!three_way_keeps_body("Old line.", "New line.", "Old line."));
    }

    #[test]
    fn a_declared_prefix_covers_a_file_under_it_and_not_a_sibling() {
        assert!(covers("src/ready.rs", "src/"));
        assert!(covers("src/ready.rs", "src/ready.rs"));
        assert!(!covers("src-extra/ready.rs", "src"));
        assert!(!covers(".chough/sessions/a.md", ".chough/archive/"));
    }

    #[test]
    fn wrapped_fix_rewrites_leading_and_embedded_specsync_change_commands() {
        assert_eq!(
            wrapped_fix("specsync change answer demo affected_specs \"cli\""),
            "chough change answer demo affected_specs \"cli\""
        );
        assert_eq!(
            wrapped_fix(
                "On this draft, declare them with `specsync change answer 'demo' affected_specs 'cli'`."
            ),
            "On this draft, declare them with `chough change answer 'demo' affected_specs 'cli'`."
        );
        assert_eq!(
            wrapped_fix("run `specsync change approve demo --actor <name>`"),
            "run `chough change approve demo --actor <name>`"
        );
        assert_eq!(
            wrapped_fix("specsync change send-back demo --actor <name> --reason \"x\""),
            "specsync change send-back demo --actor <name> --reason \"x\""
        );
    }

    #[test]
    fn frontmatter_files_reads_block_and_inline_yaml_lists() {
        let block = "---\nmodule: cli\nfiles:\n  - src/main.rs\n  - \"src/ready.rs\"\nstatus: active\n---\n# Title\n";
        assert_eq!(
            frontmatter_files(block),
            vec!["src/main.rs", "src/ready.rs"]
        );
        let inline = "---\nmodule: cli\nfiles: [src/a.rs, 'src/b.rs']\n---\n";
        assert_eq!(frontmatter_files(inline), vec!["src/a.rs", "src/b.rs"]);
    }
}
