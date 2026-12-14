---
change: chough-owned-bootstrap-paths-are-exempt-from-the-affected-paths-outside-check-in-chough-change-ready
artifact: testing
---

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
