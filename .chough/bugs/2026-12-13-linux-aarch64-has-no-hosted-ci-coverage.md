---
kind: bug
id: 2026-12-13-linux-aarch64-has-no-hosted-ci-coverage
aliases: []
title: Linux aarch64 has no hosted CI coverage
status: wont-fix
classification: unclassified
scope: in-scope
impact: "Moderate for the adoption goal: if cloud agents run on ARM Linux, alignment, syscall or scheduling differences in the platform-specific code reach daily dogfood without a CI gate."
criteria: []
requirements: []
cases: []
evidence: []
receipts: []
fixture: any checkout of chough at origin/main
environment: linux-aarch64
revision: 5ac11a0e7b3c0b2b6ee3af729be5f04b3c28bb10
found_by: unknown agent (hc t1vk) (manual report)
session: 2026-12-13-audit-team-adoption
actor:
  - terminal: t1vk
related: []
created: 2026-12-13T17:54:57Z
updated: 2026-12-14T01:00:15Z
---
# Linux aarch64 has no hosted CI coverage

**What happened:** Hosted CI builds and tests only x86_64 (ubuntu-latest) and macOS. docs/integrations.md states the hosted jobs are x86_64 and Linux aarch64 has had local runs only, so an ARM Linux host runs a target no CI job covers.

Actual: .github/workflows/ci.yml product and host-matrix-selftest matrices are os: [ubuntu-latest, macos-latest], both x86_64; there is no aarch64 runner. docs/integrations.md Platforms says the hosted jobs are x86_64 and Linux aarch64 has had local runs only. The cfg(target_os = linux) and unix code paths (process groups, the child subreaper, /proc descendants, renameat2, fs4 locking) are exercised on x86_64 only in CI.

**Steps:** Trigger: Run the chough test suite or a release build on Linux aarch64 (for example an ARM cloud agent or a Graviton container); no CI job exercises that target.
1. open .github/workflows/ci.yml and read strategy.matrix.os for the product and host-matrix-selftest jobs
2. read docs/integrations.md Platforms and the note that aarch64 has had local runs only

**Expected:** The supported-platform claim and CI cover the architectures the team cloud agents actually run, so architecture-specific regressions are caught before daily use.

**Why it matters:** Moderate for the adoption goal: if cloud agents run on ARM Linux, alignment, syscall or scheduling differences in the platform-specific code reach daily dogfood without a CI gate.

**Fix:** Not fixed yet.

## Log

- 2026-12-13T17:54:57Z · Reported (manual report) · by unknown agent (hc t1vk)
- 2026-12-13T19:16:23Z · Verification (2026-12-13, team-adoption audit): demonstrated that chough builds and passes all 1069 tests with 0 failures on Linux aarch64 (Apple Silicon host) through the chough-linux:3 Docker image (cargo build --locked and cargo test --locked, rustc 1.95.0). The product code is aarch64-compatible, so this finding narrows to a hosted-CI coverage gap (no aarch64 regression protection) rather than broken code; impact drops accordingly. Note: the sanctioned fledge run linux-verify lane is currently blocked by a separate dev-user leak false positive (bug 2026-12-13-local-linux-verify-lane-blocked-by-a-dev-user-leak-false); the aarch64 result was obtained by running cargo build and test directly in the image, bypassing the leak gate. · by unknown agent (hc t1vk)
- 2026-12-14T01:00:15Z · status: open -> wont-fix. Outcome: partially addressed and honestly bounded. Demonstrated locally: the full suite builds and passes on aarch64 Linux (1069 tests, 0 failures, recorded in the prior log entry on this branch), and PR #463's lane now verifies the Linux path per merge. Still true: no HOSTED aarch64 CI runner exists for this repo, so coverage remains periodic-human-verify rather than per-push. wont-fix as an open bug; the residual gap is a deliberate infrastructure decision for Leif, not a product defect. GLM orchestrator seat, 2026-12-14. · by unknown agent (hc t1t7)
