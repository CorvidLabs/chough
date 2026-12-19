---
id: fix-527-eof-newline-guard
state: verifying
type: bug_fix
base_commit: 49def17d00f250ec05b0593488eadaa4915d475f
---

# Fix 527 eof newline guard

## Intent

fix 527 eof newline guard

## Affected Canonical Specs

- None

## Acceptance Criteria

- tests/native.rs::the_eof_newline_contract_holds_for_the_specsync_under_test passes against the pinned SpecSync and pins the EOF contract of the materialized specs/<module>/requirements.md: exactly one trailing newline at SpecSync 6.4.4 and above, and the trailing blank line asserted as expected-behavior-per-pin below it (#527)

## No-spec Rationale

regression guard for REQ-cli-057 behavior fixed upstream in spec-sync 6.4.4; no chough contract change
