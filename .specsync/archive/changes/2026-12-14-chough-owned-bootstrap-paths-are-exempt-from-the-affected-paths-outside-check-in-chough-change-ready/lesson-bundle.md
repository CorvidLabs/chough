# Lesson bundle: chough-owned-bootstrap-paths-are-exempt-from-the-affected-paths-outside-check-in-chough-change-ready

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Chough-owned bootstrap paths are exempt from the affected-paths outside check in chough change ready
- **Kind**: BugFix
- **Specs**: cli
- **Paths**: src/ready.rs, tests/ids.rs, tests/ready.rs, changelog.d, specs/cli, INTENT.md, hi/check.md
- **Acceptance**: AC1: on a freshly chough-init'd repo, chough change ready does not report chough's own bootstrap files (.agents skill tree, .chough records incl. sessions/archive/README, .specsync baseline files, hi/ files, INTENT.md, knowledge/ scaffolding, .gitattributes) as outside the declared paths, whether untracked or newly tracked since the change base. AC2: genuinely undeclared product paths are still reported, and the fix line stays correct and complete. AC3: pinned by red-first tests in the repo's test suite.

## Evidence

- Verification commit: `201272d2ac854f1574eafb535aaca2bcaa0ed399`
- Base commit: `cea123b9286ff5db3b2390061c76f34f3263797e`
- Verified by: `specsync check --spec cli --spec records`

## From the change's context.md

# Context

# Context

Dogfood runs 1-2 (2026-12-14, throwaway repos) hit it end to end: after chough init, every
chough-owned bootstrap file (.agents skill tree, .chough records, .specsync baseline,
hi/, INTENT.md, knowledge/, .gitattributes) reports as outside the declared paths, and
the ready() fix line grows on each retry. Root cause: ready.rs exempts only SPECSYNC_OWN
(two files); nothing covers the rest of chough's own bootstrap surface. Leif's standing
direction 2026-12-14: dogfood chough on itself; observe and improve.

## From the change's testing.md

# Testing

# Testing

Red-first ready tests (bootstrap tree clean, undeclared path still reported); then
cargo fmt --check, clippy -D warnings, test --locked.
# Testing

Red-first: chough_owned_bootstrap_files_are_not_outside_the_declared_paths failed against
the unmodified ready (bootstrap files flagged, fix line growing); green after the
CHOUGH_OWN_PREFIXES exemption. Two honest discoveries along the way: (1) the existing
pin specsync_s_own_untracked_files... caught my first cut over-exempting all of
.specsync/ — narrowed to the precise SPECSYNC_OWN files + workspace filter; (2) my own
committed-bootstrap pin caught that SPECSYNC_OWN was untracked-only, so the records
commit re-flagged the baseline mid-change — the exact run-1 growth loop — made it
unconditional. Full: cargo fmt --check, clippy -D warnings, 1067 tests / 0 failed.

## Where these lessons go

- `specs/cli/cli.3md`
