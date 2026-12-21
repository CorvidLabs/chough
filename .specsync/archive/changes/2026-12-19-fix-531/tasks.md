---
change: fix-531
artifact: tasks
---

# Tasks

1. Red: `tests/audit.rs` fails against main — attribution of another change's
   findings, the session's own findings, path-coverage splitting, and the
   unchanged single-change output.
2. `src/change.rs`: open-change reading, `attribute_lines`, the attribution
   block, and the `chough change audit` wrapper (passthrough + exit code).
3. `fledge.toml`: `audit = "chough change audit"`.
4. `src/main.rs`: conditional audit read and attribution in `chough next`
   (view + text), help text updated to match (FLOW-18).
5. `src/doctor.rs`: advisory `audit_attribution` finding, same attribution,
   never exit 1.
6. `docs/cli.md`: document `chough change audit` and the next/doctor behaviour;
   the `chough change` mapping table gains the audit row.
7. `tests/next.rs`, `tests/doctor.rs`: the surface tests with the stubbed
   specsync, including the unchanged no-other-change case.
8. `.chough/cases/cli.audit-attribution.cases.toml` and the changelog fragment
   `changelog.d/2026-12-19-fix-531.md`.
9. `fledge run fmt`, `cargo test --locked`, `fledge run lint`, `chough cases
   run`; dogfood `chough change audit` against the real two-change tree.