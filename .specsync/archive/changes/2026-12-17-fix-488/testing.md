# Testing: fix-488

- Add a failing regression test in `tests/sessions.rs` covering:
  - an unreferenced valid `evidence/*.md` file ingested into `## Receipts` and `## What was verified`
  - a committed non-`.md` file and a nested file under `evidence/` preserved byte-identical and reported in `kept` on `session close` and kept by `doctor --fix`
  - a committed `.jpeg` screenshot moved beside the archived story
- Add a Chough case in `.chough/cases/history.session-close-evidence.cases.toml`.
- Run `cargo test`, `fledge run fmt`, `fledge run lint`, `chough cases run`, and `chough doctor`.
