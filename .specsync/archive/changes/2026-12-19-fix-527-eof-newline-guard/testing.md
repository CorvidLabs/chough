---
change: fix-527-eof-newline-guard
artifact: testing
---

# Testing

## Requirement Evidence

- `REQ-cli-057`: `tests/native.rs::the_eof_newline_contract_holds_for_the_specsync_under_test` runs the real `specsync change check` on the `examples/shipping` sample (no stubs, skipped only when SpecSync is off PATH, the file's existing pattern) and asserts the EOF contract of the materialized `specs/shipping/requirements.md`: exactly one trailing newline at SpecSync 6.4.4 and above, and the known trailing blank line asserted as expected-behavior-per-pin below it, naming the CI pin (6.4.0) for the bump. The change is `no_spec_change`, so this evidence links the existing REQ-cli-057 behavior the guard pins; no requirement text changes.

## Runs

- `cargo test --locked --test native the_eof_newline_contract_holds_for_the_specsync_under_test`: ok, exit 0; with `--nocapture` the per-pin branch prints "expected-behavior-per-pin: SpecSync 6.4.3 below 6.4.4 materializes the trailing blank line (#527, spec-sync #1181/#1188); the CI pin is 6.4.0."
- `cargo test --locked` (full suite): 1153 passed, 0 failed, 1 ignored, exit 0.
- `fledge run fmt`, `fledge run lint`: exit 0.
- `chough cases check`: valid, exit 0. `chough doctor --leaks`: exit 0.
