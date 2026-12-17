//! Standing project preferences and run-only consent, kept in separate records.

use crate::checkpoint::{Checkpoint, Consent, read_checkpoint, save_checkpoint};
use crate::records::{
    ensure_text, local_path, now, print_json, read_record, valid_name, write_replace,
};
use anyhow::{Context, Result, bail, ensure};
use clap::Subcommand;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::path::Path;

pub(super) const PREFERENCES: &str = ".chough/preferences.json";

/// Key, allowed values (empty means a validated name), default.
const KEYS: &[(&str, &[&str], &str)] = &[
    ("repeat-validation", &["off", "ask", "always"], "ask"),
    ("monitoring", &["off", "ask", "always"], "ask"),
    ("release", &["on-request", "standing"], "on-request"),
    (
        "monitor-initiation",
        &["capture-only", "propose-change"],
        "capture-only",
    ),
    ("librarian", &["off", "on"], "on"),
    ("library-dir", &[], "knowledge"),
    ("required-lane", &[], ""),
    // Retired in 0.6.0, which removes no records (REQ-cli-041 and REQ-history-001 are
    // removed): an earlier project's recorded value still reads, and setting it refuses.
    ("retention", &["off", "auto", "manual"], "off"),
    // A standing consent to `chough migrate --apply` (REQ-records-009).
    ("migration", &["on-request", "standing"], "on-request"),
];
const CONSENT_KEYS: [&str; 3] = ["repeat-validation", "monitoring", "release"];
/// The preference 0.6.0 retired, which `pref set` and `consent grant` refuse.
const RETIRED: &str = "retention";

/// Refuse the retired retention key, naming why, before anything is written.
fn ensure_not_retired(key: &str) -> Result<()> {
    ensure!(
        key != RETIRED,
        "refused: the retention preference and consent are retired in Chough 0.6.0, which removes no records (a session's story and its receipts stay for good), so nothing was written"
    );
    Ok(())
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Preference {
    key: String,
    value: String,
    source: String,
    scope: String,
    set_at_unix_seconds: u64,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Preferences {
    schema_version: u32,
    preferences: Vec<Preference>,
}

#[derive(Subcommand)]
pub(super) enum PrefCommand {
    /// Show effective preferences and where each value came from.
    Show,
    /// Record a standing project preference stated by a human.
    Set {
        key: String,
        value: String,
        /// The human statement or reference this preference comes from.
        #[arg(long)]
        source: String,
    },
    /// Remove a standing preference so the default applies again.
    Unset {
        key: String,
        /// The human statement or reference this removal comes from.
        #[arg(long)]
        source: String,
    },
}

#[derive(Subcommand)]
pub(super) enum ConsentCommand {
    /// Show run consents for the current objective.
    Show,
    /// Record consent for this objective only; it never becomes a standing preference.
    Grant {
        /// The consent to grant: repeat-validation, monitoring or release.
        key: String,
        /// The human statement or reference this consent comes from.
        #[arg(long)]
        source: String,
    },
    /// Withdraw a run consent.
    Revoke {
        /// The consent to withdraw: repeat-validation, monitoring or release.
        key: String,
    },
}

fn key_definition(key: &str) -> Result<(&'static [&'static str], &'static str)> {
    KEYS.iter()
        .find(|(name, _, _)| *name == key)
        .map(|(_, values, default)| (*values, *default))
        .with_context(|| {
            format!(
                "unknown preference {}; known: {}",
                crate::leaks::shown("key", key),
                KEYS.iter()
                    .map(|(name, _, _)| *name)
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        })
}

fn read_preferences(root: &Path) -> Result<Preferences> {
    let path = local_path(root, PREFERENCES)?;
    if !path.exists() {
        return Ok(Preferences {
            schema_version: 1,
            preferences: vec![],
        });
    }
    let preferences: Preferences =
        serde_json::from_str(&read_record(&path)?).context("invalid preferences record")?;
    ensure!(
        preferences.schema_version == 1,
        "unsupported preferences schema_version"
    );
    for preference in &preferences.preferences {
        validate_value(&preference.key, &preference.value)?;
        ensure!(
            preference.scope == "project",
            "preference scope must be project"
        );
    }
    Ok(preferences)
}

/// #384 (s1-F12): `required-lane` is read as `fledge lanes run <lane>`, so while
/// `fledge.toml` is readable the value must be a lane it defines, and a refusal names
/// the lanes it holds. A tree without a readable, parseable `fledge.toml` cannot be
/// checked, so the preference stands as a name.
fn ensure_defined_lane(root: &Path, lane: &str) -> Result<()> {
    let Ok(path) = local_path(root, "fledge.toml") else {
        return Ok(());
    };
    if !path.is_file() {
        return Ok(());
    }
    let Ok(text) = std::fs::read_to_string(&path) else {
        return Ok(());
    };
    let Ok(config) = toml::from_str::<toml::Value>(&text) else {
        return Ok(());
    };
    let Some(lanes) = config.get("lanes").and_then(toml::Value::as_table) else {
        bail!(
            "required-lane \"{lane}\" names no lane: fledge.toml defines no [lanes], so `fledge lanes run {lane}` has nothing to run"
        );
    };
    if !lanes.contains_key(lane) {
        let mut defined: Vec<&str> = lanes.keys().map(String::as_str).collect();
        defined.sort_unstable();
        let defined = if defined.is_empty() {
            "none".to_string()
        } else {
            defined.join(", ")
        };
        bail!(
            "required-lane \"{lane}\" is not a lane in fledge.toml; the lanes it defines are {defined}"
        );
    }
    Ok(())
}

fn validate_value(key: &str, value: &str) -> Result<()> {
    let (values, _) = key_definition(key)?;
    if values.is_empty() {
        ensure!(valid_name(value), "{key} needs a simple name value");
    } else {
        ensure!(
            values.contains(&value),
            "{key} accepts {}",
            values.join(", ")
        );
    }
    Ok(())
}

/// The effective value and its origin for a key.
pub(super) fn effective(root: &Path, key: &str) -> Result<(String, String)> {
    let (_, default) = key_definition(key)?;
    Ok(read_preferences(root)?
        .preferences
        .into_iter()
        .find(|preference| preference.key == key)
        .map_or((default.to_string(), "default".into()), |preference| {
            (
                preference.value,
                format!("standing preference: {}", preference.source),
            )
        }))
}

/// Why an optional track may run now, or None when nobody authorized it.
pub(super) fn authorized(root: &Path, session: &Checkpoint, key: &str) -> Result<Option<String>> {
    if let Some(consent) = session
        .run_consents
        .iter()
        .find(|consent| consent.key == key && consent.objective == session.objective)
    {
        return Ok(Some(format!("run consent: {}", consent.source)));
    }
    let (value, origin) = effective(root, key)?;
    Ok(matches!(value.as_str(), "always" | "standing" | "auto").then_some(origin))
}

pub(super) fn pref(root: &Path, command: PrefCommand) -> Result<()> {
    // REQ-cli-040, REQ-cli-069 (#330 review): `.chough/preferences.json` is a committed
    // record, so a write takes the writer lock before it reads, and refuses while a path
    // under `.chough/` is unmerged, as every other writer does; `show` only reads. A
    // busy refusal names the preferences file, not a session checkpoint (#352 s3 class).
    if !matches!(command, PrefCommand::Show) {
        crate::sessions::lock_project_writing(root, ".chough/preferences.json")?;
    }
    let mut preferences = read_preferences(root)?;
    match command {
        PrefCommand::Show => {}
        PrefCommand::Set {
            key,
            mut value,
            mut source,
        } => {
            ensure_not_retired(&key)?;
            ensure_text("source", &source)?;
            validate_value(&key, &value)?;
            // #384 (s1-F12): required-lane names a lane `fledge lanes run` can run.
            if key == "required-lane" {
                ensure_defined_lane(root, &value)?;
            }
            // REQ-records-006: preferences.json is committed; its value and source pass
            // the leak guard, refused or redacted under --redact.
            let local = crate::leaks::Local::current();
            let redacted = crate::leaks::guard(local, "--source", &mut source)?
                + crate::leaks::guard(local, "value", &mut value)?;
            if redacted > 0 {
                eprintln!("chough: redacted {redacted} value(s) in {PREFERENCES} (--redact)");
            }
            preferences
                .preferences
                .retain(|preference| preference.key != key);
            preferences.preferences.push(Preference {
                key,
                value,
                source,
                scope: "project".into(),
                set_at_unix_seconds: now()?,
            });
            preferences
                .preferences
                .sort_by(|left, right| left.key.cmp(&right.key));
            write_replace(
                root,
                PREFERENCES,
                &(serde_json::to_string_pretty(&preferences)? + "\n"),
            )?;
        }
        PrefCommand::Unset { key, source } => {
            ensure_text("source", &source)?;
            key_definition(&key)?;
            let before = preferences.preferences.len();
            preferences
                .preferences
                .retain(|preference| preference.key != key);
            ensure!(
                preferences.preferences.len() < before,
                "{key} has no standing preference"
            );
            write_replace(
                root,
                PREFERENCES,
                &(serde_json::to_string_pretty(&preferences)? + "\n"),
            )?;
        }
    }
    let mut effective_values = serde_json::Map::new();
    for (key, _, _) in KEYS {
        let (value, origin) = effective(root, key)?;
        effective_values.insert((*key).into(), json!({"value": value, "origin": origin}));
    }
    print_json(&json!({
        "schema_version": 1,
        "effective": effective_values,
        "note": "Standing preferences apply to this project until a human changes them; run consents live in the checkpoint and end with the objective.",
    }))
}

pub(super) fn consent(root: &Path, command: ConsentCommand) -> Result<()> {
    let mut session = read_checkpoint(root)?;
    match command {
        ConsentCommand::Show => {}
        ConsentCommand::Grant { key, source } => {
            ensure_not_retired(&key)?;
            ensure!(
                CONSENT_KEYS.contains(&key.as_str()),
                "run consent applies to {}",
                CONSENT_KEYS.join(", ")
            );
            ensure_text("source", &source)?;
            session.run_consents.retain(|consent| consent.key != key);
            session.run_consents.push(Consent {
                key,
                source,
                objective: session.objective.clone(),
                granted_at_unix_seconds: now()?,
            });
            save_checkpoint(root, &mut session)?;
        }
        ConsentCommand::Revoke { key } => {
            let before = session.run_consents.len();
            session.run_consents.retain(|consent| consent.key != key);
            if session.run_consents.len() == before {
                bail!("no run consent for {}", crate::leaks::shown("key", &key));
            }
            save_checkpoint(root, &mut session)?;
        }
    }
    print_json(&json!({
        "schema_version": 1,
        "objective": session.objective,
        "run_consents": session.run_consents,
    }))
}
