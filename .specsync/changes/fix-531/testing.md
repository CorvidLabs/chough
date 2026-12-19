---
change: fix-531
artifact: testing
---

# Testing

Red first: `tests/audit.rs` is written against main and fails (the attribution
does not exist), then passes after the change. The tests use the fixture's
stubbed `specsync` for the command surfaces and fixture text for the parser, so
no real SpecSync run is needed; the real two-change tree reproduces the issue
live before the fix and shows the attributed output after it.

Cases (`.chough/cases/cli.audit-attribution.cases.toml`) accept REQ-cli-083:

- another change's finding is labeled with its id and `not yours` with the
  wait-or-ask advice, and the wrapper still exits with SpecSync's code;
- the session's own finding is marked as this session's with the chough wrapper
  fix command;
- a path-coverage finding splits per declaring change, unknown paths unattributed;
- a single-change tree and a clean audit add no attribution lines (old input
  passes);
- unrecognized audit lines stay unattributed and are never rewritten.

Repository checks: `fledge run fmt`, `cargo test --locked`, `fledge run lint`,
`chough cases run`, and `chough change audit` dogfooded against the real
`fix-531` + `other-work` tree (issue #531's reproduce steps).