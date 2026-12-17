---
id: fix-w3-lane-restore
state: verifying
type: feature
base_commit: f720b68f807e51db90dd53a40ca1ff5a803231d2
---

# Fix-w3-lane-restore

## Intent

fix-w3-lane-restore

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- pref set required-lane validates against fledge.toml lanes and next at test names the runnable lane command (#384); change --help docstring names ship (REQ-cli-059); stale canonical finding in change ready offers commit-named restore hint without inner backticks (#444); cargo fmt, clippy, and targeted tests pass.

## No-spec Rationale

Implementation and test fixes for existing specs (required-lane validation and runnable hint in #384, stale canonical restore hint in #444, and change --help ship discoverability for REQ-cli-059); no canonical spec text changes.
