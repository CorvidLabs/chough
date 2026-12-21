---
kind: bug
id: 2026-12-20-case-runner-records-linux-only-cases-as-failed-on-macos
aliases: []
title: case-runner-records-linux-only-cases-as-failed-on-macos
status: open
classification: environment
scope: in-scope
impact: "No product impact: the fix is type-checked (ungated cargo check --test change) and Linux CI runs the test; the record only blocks this session's test -> accept advance until linked"
criteria: []
requirements: []
cases: [TC-cli-refused-check-non-utf8-path-unprotected]
evidence: [2026-12-20-fix-528-ci/2026-12-20-tc-cli-refused-check-non-utf8-path-unprotected]
receipts: []
environment: local-macos-arm64
revision: 5f748b28704da4380b8f452bd45bd6d9a6bddb26
found_by: unknown agent (hc t29c) (manual report)
session: 2026-12-20-fix-528-ci
actor:
  - terminal: t29c
related: []
created: 2026-12-20T04:39:37Z
updated: 2026-12-20T04:51:21Z
---
# case-runner-records-linux-only-cases-as-failed-on-macos

**What happened:** chough cases run --environment local TC-cli-refused-check-non-utf8-path-unprotected recorded outcome failed on this macOS machine: the bound test is #[cfg(target_os = "linux")] so cargo test collected 0 tests and the expected '1 passed' fragments were absent

Actual: The run was recorded as a failed case observation, and the stage machine then refuses test -> accept until the failure is rerun-passed (impossible on macOS) or linked to a bug

**Steps:** Trigger: Running the Linux-only case TC-cli-refused-check-non-utf8-path-unprotected (added by fix-528-ci) on macOS, and passing --environment local although the case lists only local-linux-aarch64 and ci-linux
1. On macOS: chough cases run --environment local TC-cli-refused-check-non-utf8-path-unprotected
2. Observe the recorded observation 2026-12-20-tc-cli-refused-check-non-utf8-path-unprotected with result failed

**Expected:** A case whose bound test cannot exist on the host platform is skipped or refused at the run, not recorded as a product failure; --environment should be one the case lists

**Why it matters:** No product impact: the fix is type-checked (ungated cargo check --test change) and Linux CI runs the test; the record only blocks this session's test -> accept advance until linked

**Fix:** Not fixed yet.

## Log

- 2026-12-20T04:39:37Z · Reported (manual report); evidence: [2026-12-20-tc-cli-refused-check-non-utf8-path-unprotected](../sessions/2026-12-20-fix-528-ci/evidence/2026-12-20-tc-cli-refused-check-non-utf8-path-unprotected.md) · by unknown agent (hc t29c)
- 2026-12-20T04:51:21Z · Evidence now in its archived session: [2026-12-20-tc-cli-refused-check-non-utf8-path-unprotected](../archive/sessions/2026-12-20-fix-528-ci.md) · by unknown agent (hc t1x6)
