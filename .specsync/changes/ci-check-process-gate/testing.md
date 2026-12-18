---
change: ci-check-process-gate
artifact: testing
---

# Testing

Integration tests in `tests/ci_check.rs` cover:

- Code-only PR without session/change fails with exit code 1 naming every missing item.
- Docs-only PR passes with `mode: "docs-only"`.
- PR with session + SpecSync change + cited existing HI ID passes (`mode: "verified"`) for both active and archived session/change paths.
- Explicit waiver with `--waived-by` and `--waiver-reason` passes (`mode: "waived"`) and reports the waiver; partial or blank waiver flags fail.
- `--json` output shape matches the documented schema (`passed`, `mode`, `base`, `touched_code`, `sessions`, `changes`, `hi_ids`, `missing`, `waiver`).
- Custom `--code-path` and `.chough/policy.toml` configuration.

Existing suites `tests/cli.rs` and `tests/docs.rs` verify CLI behavior and help/docs parity.
