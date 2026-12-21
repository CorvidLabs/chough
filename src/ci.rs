//! Reusable CI process gate (`chough ci check`, REQ-cli-082).
//!
//! Inspects `merge-base(<base>, HEAD)..HEAD` and verifies that pull requests touching
//! product code or configuration carry the repository's Chough session, SpecSync change,
//! and existing HI criterion references, while allowing docs-only PRs and explicit
//! CI-verified waivers. Strictly read-only.

use anyhow::{Context, Result, bail, ensure};
use clap::{Args, Subcommand};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use crate::records::print_json;

const POLICY_PATH: &str = ".chough/policy.toml";

const DEFAULT_EXCLUDED_PREFIXES: &[&str] = &[
    "docs",
    "knowledge",
    "changelog.d",
    ".chough",
    ".specsync",
    "hi",
    "specs",
];

#[derive(Subcommand)]
pub(super) enum CiCommand {
    /// Verify that a diff touching product code or configuration carries Chough session,
    /// SpecSync change, and HI criterion records (REQ-cli-082).
    Check(CiCheckArgs),
}

#[derive(Args)]
pub(super) struct CiCheckArgs {
    /// Base Git ref to diff against (defaults to auto-detected origin/main, main,
    /// origin/master, or master).
    #[arg(long)]
    pub(super) base: Option<String>,
    /// Path prefix considered product code or configuration (repeatable). When omitted,
    /// `.chough/policy.toml` is consulted if present; otherwise non-docs/process paths count.
    #[arg(long = "code-path")]
    pub(super) code_paths: Vec<String>,
    /// Actor granting an explicit process waiver (requires --waiver-reason).
    #[arg(long)]
    pub(super) waived_by: Option<String>,
    /// Reason for an explicit process waiver (requires --waived-by).
    #[arg(long)]
    pub(super) waiver_reason: Option<String>,
    /// Print the check result as JSON.
    #[arg(long)]
    pub(super) json: bool,
}

#[derive(Deserialize, Default)]
struct CiPolicyFile {
    #[serde(default)]
    code_paths: Vec<String>,
    #[serde(default)]
    ignore_paths: Vec<String>,
    #[serde(default)]
    ci: Option<CiPolicySection>,
}

#[derive(Deserialize, Default)]
struct CiPolicySection {
    #[serde(default)]
    code_paths: Vec<String>,
    #[serde(default)]
    ignore_paths: Vec<String>,
}

#[derive(Serialize)]
struct WaiverReport {
    by: String,
    reason: String,
}

#[derive(Serialize)]
struct CiCheckReport {
    passed: bool,
    mode: &'static str,
    base: String,
    touched_code: Vec<String>,
    sessions: Vec<String>,
    changes: Vec<String>,
    hi_ids: Vec<String>,
    missing: Vec<String>,
    waiver: Option<WaiverReport>,
}

struct DiffEntries {
    /// Every path changed in `merge-base..HEAD` (including deletions and renames).
    all_changed: BTreeSet<String>,
    /// Paths added or modified in `merge-base..HEAD` (excludes deletions).
    added_or_modified: BTreeSet<String>,
}

/// Run a `chough ci` subcommand. Returns `Ok(true)` when the command should exit 1
/// (gate failed after printing its report), `Ok(false)` when it exits 0.
pub(super) fn run(root: &Path, command: CiCommand) -> Result<bool> {
    match command {
        CiCommand::Check(args) => check(root, args),
    }
}

fn check(root: &Path, args: CiCheckArgs) -> Result<bool> {
    let waiver = parse_waiver(args.waived_by, args.waiver_reason)?;
    let base = resolve_base_ref(root, args.base.as_deref())?;
    let merge_base = git_merge_base(root, &base)?;
    let diff = git_diff_entries(root, &merge_base)?;

    let policy = load_policy(root)?;
    let touched_code: Vec<String> = diff
        .all_changed
        .iter()
        .filter(|path| is_code_path(path, &args.code_paths, &policy))
        .cloned()
        .collect();

    let sessions: Vec<String> = diff
        .added_or_modified
        .iter()
        .filter(|path| is_session_path(path))
        .cloned()
        .collect();

    let change_files: Vec<String> = diff
        .added_or_modified
        .iter()
        .filter(|path| is_specsync_change_path(path))
        .cloned()
        .collect();

    let changes: Vec<String> = change_files
        .iter()
        .filter_map(|path| specsync_change_root(path))
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();

    let has_specsync = root.join(".specsync").is_dir();
    let has_hi = root.join("hi").is_dir() || root.join("INTENT.md").is_file();

    let hi_ids: Vec<String> = if has_hi {
        let existing = collect_existing_hi_ids(root)?;
        let mut cited = BTreeSet::new();
        for rel in sessions.iter().chain(change_files.iter()) {
            let full = root.join(rel);
            if full.is_file()
                && let Ok(text) = std::fs::read_to_string(&full)
            {
                for id in extract_hi_ids(&text) {
                    if existing.contains(&id) {
                        cited.insert(id);
                    }
                }
            }
        }
        cited.into_iter().collect()
    } else {
        Vec::new()
    };

    if let Some(waiver) = waiver {
        let report = CiCheckReport {
            passed: true,
            mode: "waived",
            base,
            touched_code,
            sessions,
            changes,
            hi_ids,
            missing: Vec::new(),
            waiver: Some(waiver),
        };
        emit_report(&report, args.json, has_specsync, has_hi)?;
        return Ok(false);
    }

    if touched_code.is_empty() {
        let report = CiCheckReport {
            passed: true,
            mode: "docs-only",
            base,
            touched_code,
            sessions,
            changes,
            hi_ids,
            missing: Vec::new(),
            waiver: None,
        };
        emit_report(&report, args.json, has_specsync, has_hi)?;
        return Ok(false);
    }

    let mut missing = Vec::new();
    if sessions.is_empty() {
        missing.push(
            "Chough session file (.chough/sessions/*/session.md or .chough/archive/sessions/*.md) — run `chough session new <change-id>`".to_string(),
        );
    }
    if has_specsync && changes.is_empty() {
        missing.push(
            "SpecSync change (.specsync/changes/** or .specsync/archive/changes/**) — run `chough change new <description>`".to_string(),
        );
    }
    if has_hi && hi_ids.is_empty() {
        missing.push(
            "existing HI criterion ID cited in touched session or change files (e.g. from hi/ or INTENT.md)".to_string(),
        );
    }

    let passed = missing.is_empty();
    let report = CiCheckReport {
        passed,
        mode: if passed { "verified" } else { "failed" },
        base,
        touched_code,
        sessions,
        changes,
        hi_ids,
        missing,
        waiver: None,
    };
    emit_report(&report, args.json, has_specsync, has_hi)?;
    Ok(!passed)
}

fn parse_waiver(
    waived_by: Option<String>,
    waiver_reason: Option<String>,
) -> Result<Option<WaiverReport>> {
    match (waived_by, waiver_reason) {
        (None, None) => Ok(None),
        (Some(by), Some(reason)) => {
            let by = by.trim().to_string();
            let reason = reason.trim().to_string();
            ensure!(
                !by.is_empty() && !reason.is_empty(),
                "waiver requires both non-empty --waived-by and --waiver-reason"
            );
            Ok(Some(WaiverReport { by, reason }))
        }
        _ => bail!("waiver requires both non-empty --waived-by and --waiver-reason"),
    }
}

fn emit_report(
    report: &CiCheckReport,
    as_json: bool,
    has_specsync: bool,
    has_hi: bool,
) -> Result<()> {
    if as_json {
        print_json(&serde_json::to_value(report)?)?;
        return Ok(());
    }
    match report.mode {
        "docs-only" => {
            println!("chough ci check: PASS (docs-only)");
            println!("Base: {}", report.base);
            println!("No product code or configuration files changed.");
        }
        "waived" => {
            println!("chough ci check: PASS (waived)");
            println!("Base: {}", report.base);
            if let Some(waiver) = &report.waiver {
                println!("Waived by: {}", waiver.by);
                println!("Reason: {}", waiver.reason);
            }
        }
        "verified" => {
            println!("chough ci check: PASS (verified)");
            println!("Base: {}", report.base);
            println!("Code/config files changed: {}", report.touched_code.len());
            println!("Sessions: {}", report.sessions.join(", "));
            if has_specsync {
                println!("SpecSync changes: {}", report.changes.join(", "));
            }
            if has_hi {
                println!("HI criteria: {}", report.hi_ids.join(", "));
            }
        }
        _ => {
            println!("chough ci check: FAIL");
            println!("Base: {}", report.base);
            let shown: Vec<&str> = report
                .touched_code
                .iter()
                .take(10)
                .map(String::as_str)
                .collect();
            let extra = report.touched_code.len().saturating_sub(shown.len());
            if extra > 0 {
                println!(
                    "Code/config files changed ({}): {}, and {} more",
                    report.touched_code.len(),
                    shown.join(", "),
                    extra
                );
            } else {
                println!(
                    "Code/config files changed ({}): {}",
                    report.touched_code.len(),
                    shown.join(", ")
                );
            }
            println!("Missing required process records:");
            for item in &report.missing {
                println!("  - {item}");
            }
        }
    }
    Ok(())
}

fn load_policy(root: &Path) -> Result<(Vec<String>, Vec<String>)> {
    let path = root.join(POLICY_PATH);
    if !path.exists() {
        return Ok((Vec::new(), Vec::new()));
    }
    let text =
        std::fs::read_to_string(&path).with_context(|| format!("failed to read {POLICY_PATH}"))?;
    let parsed: CiPolicyFile =
        toml::from_str(&text).with_context(|| format!("{POLICY_PATH} is not valid TOML"))?;
    let mut code_paths = parsed.code_paths;
    let mut ignore_paths = parsed.ignore_paths;
    if let Some(ci) = parsed.ci {
        code_paths.extend(ci.code_paths);
        ignore_paths.extend(ci.ignore_paths);
    }
    Ok((code_paths, ignore_paths))
}

fn is_code_path(
    path: &str,
    cli_code_paths: &[String],
    policy: &(Vec<String>, Vec<String>),
) -> bool {
    let normalized = path.strip_prefix("./").unwrap_or(path);
    if !cli_code_paths.is_empty() {
        return cli_code_paths
            .iter()
            .any(|prefix| matches_prefix(normalized, prefix));
    }
    let (policy_code, policy_ignore) = policy;
    if !policy_code.is_empty() {
        let matched = policy_code
            .iter()
            .any(|prefix| matches_prefix(normalized, prefix));
        let ignored = policy_ignore
            .iter()
            .any(|prefix| matches_prefix(normalized, prefix));
        return matched && !ignored;
    }
    if policy_ignore
        .iter()
        .any(|prefix| matches_prefix(normalized, prefix))
    {
        return false;
    }
    if normalized.ends_with(".md") {
        return false;
    }
    !DEFAULT_EXCLUDED_PREFIXES
        .iter()
        .any(|prefix| matches_prefix(normalized, prefix))
}

fn matches_prefix(path: &str, raw_prefix: &str) -> bool {
    let prefix = raw_prefix
        .trim()
        .strip_prefix("./")
        .unwrap_or(raw_prefix.trim())
        .trim_end_matches('/');
    if prefix.is_empty() {
        return false;
    }
    path == prefix
        || path
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with('/'))
}

fn is_session_path(path: &str) -> bool {
    if let Some(rest) = path.strip_prefix(".chough/sessions/")
        && let Some(slug) = rest.strip_suffix("/session.md")
    {
        return !slug.is_empty() && !slug.contains('/');
    }
    if let Some(rest) = path.strip_prefix(".chough/archive/sessions/")
        && let Some(stem) = rest.strip_suffix(".md")
    {
        return !stem.is_empty() && !stem.contains('/');
    }
    false
}

fn is_specsync_change_path(path: &str) -> bool {
    specsync_change_root(path).is_some()
}

fn specsync_change_root(path: &str) -> Option<String> {
    for prefix in [".specsync/changes/", ".specsync/archive/changes/"] {
        if let Some(rest) = path.strip_prefix(prefix) {
            let change_id = rest.split('/').next().unwrap_or_default();
            if !change_id.is_empty() {
                return Some(format!("{prefix}{change_id}"));
            }
        }
    }
    None
}

fn resolve_base_ref(root: &Path, explicit: Option<&str>) -> Result<String> {
    if let Some(base) = explicit {
        let base = base.trim();
        ensure!(!base.is_empty(), "--base must not be blank");
        ensure!(
            !base.chars().any(char::is_control),
            "--base must not contain control characters"
        );
        ensure!(
            git_ref_exists(root, base),
            "the given --base ref does not resolve in this Git repository"
        );
        return Ok(base.to_string());
    }
    // Try origin/HEAD first when present.
    if let Ok(output) = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["symbolic-ref", "--quiet", "refs/remotes/origin/HEAD"])
        .output()
        && output.status.success()
    {
        let raw = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if let Some(short) = raw.strip_prefix("refs/remotes/")
            && git_ref_exists(root, short)
        {
            return Ok(short.to_string());
        }
    }
    for candidate in ["origin/main", "main", "origin/master", "master"] {
        if git_ref_exists(root, candidate) {
            return Ok(candidate.to_string());
        }
    }
    bail!(
        "could not auto-detect base branch (tried origin/HEAD, origin/main, main, origin/master, master); pass --base <REF>"
    )
}

fn git_ref_exists(root: &Path, reference: &str) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["rev-parse", "--verify", "--quiet"])
        .arg(format!("{reference}^{{commit}}"))
        .output()
        .is_ok_and(|out| out.status.success())
}

fn git_merge_base(root: &Path, base: &str) -> Result<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["merge-base", base, "HEAD"])
        .output()
        .context("failed to invoke git merge-base")?;
    ensure!(
        output.status.success(),
        "git merge-base {base} HEAD failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    let sha = String::from_utf8_lossy(&output.stdout).trim().to_string();
    ensure!(
        !sha.is_empty(),
        "git merge-base {base} HEAD returned empty output"
    );
    Ok(sha)
}

fn git_diff_entries(root: &Path, merge_base: &str) -> Result<DiffEntries> {
    let range = format!("{merge_base}..HEAD");
    let output = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "-c",
            "core.quotepath=false",
            "diff",
            "--name-status",
            "--relative",
            "-z",
            &range,
        ])
        .output()
        .context("failed to invoke git diff")?;
    ensure!(
        output.status.success(),
        "git diff {range} failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    let mut all_changed = BTreeSet::new();
    let mut added_or_modified = BTreeSet::new();
    let mut parts = output
        .stdout
        .split(|&byte| byte == 0)
        .filter(|slice| !slice.is_empty());
    while let Some(status_bytes) = parts.next() {
        let status = String::from_utf8_lossy(status_bytes);
        if status.starts_with('R') || status.starts_with('C') {
            let Some(old_bytes) = parts.next() else {
                break;
            };
            let Some(new_bytes) = parts.next() else {
                break;
            };
            let old_path = String::from_utf8_lossy(old_bytes).to_string();
            let new_path = String::from_utf8_lossy(new_bytes).to_string();
            if status.starts_with('R') {
                all_changed.insert(old_path);
            }
            all_changed.insert(new_path.clone());
            added_or_modified.insert(new_path);
        } else {
            let Some(path_bytes) = parts.next() else {
                break;
            };
            let path = String::from_utf8_lossy(path_bytes).to_string();
            all_changed.insert(path.clone());
            if !status.starts_with('D') {
                added_or_modified.insert(path);
            }
        }
    }
    Ok(DiffEntries {
        all_changed,
        added_or_modified,
    })
}

fn collect_existing_hi_ids(root: &Path) -> Result<BTreeSet<String>> {
    let mut ids = BTreeSet::new();
    let intent = root.join("INTENT.md");
    if intent.is_file()
        && let Ok(text) = std::fs::read_to_string(&intent)
    {
        collect_defined_hi_ids(&text, &mut ids);
    }
    let hi_dir = root.join("hi");
    if hi_dir.is_dir() {
        walk_hi_markdown(&hi_dir, &mut ids)?;
    }
    Ok(ids)
}

fn walk_hi_markdown(dir: &Path, ids: &mut BTreeSet<String>) -> Result<()> {
    for entry in std::fs::read_dir(dir)
        .with_context(|| format!("failed to read directory {}", dir.display()))?
    {
        let entry = entry?;
        let file_type = entry.file_type()?;
        if file_type.is_symlink() {
            continue;
        }
        let path = entry.path();
        if file_type.is_dir() {
            walk_hi_markdown(&path, ids)?;
        } else if file_type.is_file()
            && path.extension().is_some_and(|ext| ext == "md")
            && let Ok(text) = std::fs::read_to_string(&path)
        {
            collect_defined_hi_ids(&text, ids);
        }
    }
    Ok(())
}

/// Extract criterion IDs defined on bullet or heading lines of `hi/*.md` or `INTENT.md`,
/// e.g. `- **FLOW-16** ...`, `- ASSET-15.a: ...`, or `### DRIVE-12`.
fn collect_defined_hi_ids(text: &str, out: &mut BTreeSet<String>) {
    for line in text.lines() {
        let trimmed = line.trim_start();
        let rest = if let Some(after) = trimmed
            .strip_prefix("- ")
            .or_else(|| trimmed.strip_prefix("* "))
        {
            after.trim_start()
        } else if trimmed.starts_with('#') {
            trimmed.trim_start_matches('#').trim_start()
        } else {
            continue;
        };
        let token = rest
            .split_whitespace()
            .next()
            .unwrap_or_default()
            .trim_matches(|ch: char| matches!(ch, '*' | '`' | '[' | ']' | ':' | ','));
        let token = token.trim_end_matches('.');
        if is_valid_hi_id(token) {
            out.insert(token.to_string());
        }
    }
}

/// Scan arbitrary text for tokens matching `[A-Z][A-Z0-9_-]*-[0-9]+(\.[a-z0-9]+)*`.
fn extract_hi_ids(text: &str) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if is_hi_span_byte(bytes[i]) {
            let start = i;
            while i < bytes.len() && is_hi_span_byte(bytes[i]) {
                i += 1;
            }
            let candidate = text[start..i].trim_end_matches(['.', '-']);
            if is_valid_hi_id(candidate) {
                ids.insert(candidate.to_string());
            }
        } else {
            i += 1;
        }
    }
    ids
}

fn is_hi_span_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'.')
}

/// Exact matcher for `[A-Z][A-Z0-9_-]*-[0-9]+(\.[a-z0-9]+)*`.
fn is_valid_hi_id(candidate: &str) -> bool {
    let bytes = candidate.as_bytes();
    if bytes.is_empty() || !bytes[0].is_ascii_uppercase() {
        return false;
    }
    let (base, suffix) = match candidate.split_once('.') {
        Some((base, rest)) => (base, Some(rest)),
        None => (candidate, None),
    };
    if let Some(rest) = suffix {
        if rest.is_empty() {
            return false;
        }
        for seg in rest.split('.') {
            if seg.is_empty()
                || !seg
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            {
                return false;
            }
        }
    }
    let Some((family, number)) = base.rsplit_once('-') else {
        return false;
    };
    if family.is_empty() || number.is_empty() {
        return false;
    }
    if !family
        .bytes()
        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || matches!(b, b'_' | b'-'))
    {
        return false;
    }
    number.bytes().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hi_id_grammar_matches_expected_forms() {
        assert!(is_valid_hi_id("ASSET-15.a"));
        assert!(is_valid_hi_id("FLOW-16"));
        assert!(is_valid_hi_id("DRIVE-12"));
        assert!(is_valid_hi_id("MY_FAM-2-3.a.1"));
        assert!(!is_valid_hi_id("REQ-cli-082"));
        assert!(!is_valid_hi_id("2026-12-18"));
        assert!(!is_valid_hi_id("FLOW-16."));
        assert!(!is_valid_hi_id("FLOW-16.A"));
        assert!(!is_valid_hi_id("flow-16"));
    }

    #[test]
    fn extract_hi_ids_strips_surrounding_punctuation() {
        let text = "Criteria: [FLOW-16, ASSET-15.a]. Also `DRIVE-12` and REQ-cli-082.";
        let ids: Vec<String> = extract_hi_ids(text).into_iter().collect();
        assert_eq!(ids, vec!["ASSET-15.a", "DRIVE-12", "FLOW-16"]);
    }
}
