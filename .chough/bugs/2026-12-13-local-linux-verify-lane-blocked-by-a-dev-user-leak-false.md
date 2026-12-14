---
kind: bug
id: 2026-12-13-local-linux-verify-lane-blocked-by-a-dev-user-leak-false
aliases: []
title: Local Linux verify lane blocked by a dev-user leak false positive in the records case file
status: wont-fix
classification: unclassified
scope: in-scope
impact: "The sanctioned local Linux verification path is unusable as-is. Any agent or maintainer verifying chough on Linux through the Docker lane hits this failure, and it masks whether the product code builds and tests on aarch64. The Linux verification criterion is DRIVE-22 / REQ-cli-058 per tools/linux/README.md. It also shows the leak scanner is environment-sensitive: it flags whichever username the verifying process runs as."
criteria: []
requirements: []
cases: []
evidence: []
receipts: []
fixture: .chough/cases/records.control-and-echo.cases.toml line 134, the title of TC-records-a-file-url-is-checked-like-its-path, from PR 418.
environment: chough-linux:3 Docker image on Linux aarch64 (Apple Silicon host), user dev uid 501; fledge 1.8.0 in container (1.8.1 on host); commit 67bd0759 on audit/team-adoption-hardening, which is origin/main plus chough records.
revision: 67bd0759c61590d2eb9b0b29b03986007f7a7469
found_by: unknown agent (hc t1vk) (manual report)
session: 2026-12-13-audit-team-adoption
actor:
  - terminal: t1vk
related: []
created: 2026-12-13T19:05:01Z
updated: 2026-12-14T01:00:20Z
---
# Local Linux verify lane blocked by a dev-user leak false positive in the records case file

**What happened:** fledge run linux-verify fails at the leak step with a user-name finding at line 134 of .chough/cases/records.control-and-echo.cases.toml, and the verify lane exits 1 before reaching the build and test steps.

Actual: The leak scanner scans for the username the process runs as (src/leaks.rs getpwuid_r lines 132-160 and user_names line 688). The container runs as dev, so the dev sample data in the case file (added in PR 418) is flagged as a user-name leak. macOS (user tob) and GitHub CI (no dev user) are unaffected, which is why origin/main CI is green.

**Steps:** Trigger: Run fledge run linux-verify in the chough-linux:3 Docker image, which runs as user dev (uid 501), on a commit whose case files contain the sample username dev.
1. Run fledge run linux-image to build chough-linux:1/2/3; image 2 adds the dev user at uid 501.
2. Run fledge run linux-verify.
3. Observe the leak step report a user-name finding at line 134 of the records case file and the lane exit 1.
4. Confirm the cause: docker run --rm chough-linux:3 whoami prints dev, and the same doctor --leaks scan on macOS (user tob) prints zero findings.

**Expected:** The verify lane passes on Linux the same as on GitHub CI; ubuntu CI runners have no dev user, so the case files dev sample data is not flagged.

**Why it matters:** The sanctioned local Linux verification path is unusable as-is. Any agent or maintainer verifying chough on Linux through the Docker lane hits this failure, and it masks whether the product code builds and tests on aarch64. The Linux verification criterion is DRIVE-22 / REQ-cli-058 per tools/linux/README.md. It also shows the leak scanner is environment-sensitive: it flags whichever username the verifying process runs as.

**Fix:** Not fixed yet.

## Log

- 2026-12-13T19:05:01Z · Reported (manual report) · by unknown agent (hc t1vk)
- 2026-12-14T01:00:20Z · status: open -> wont-fix. Outcome: fixed by the choughci container-user rename (PR #463, fix/linux-lane-leak-false-positive) - the verify lane's leaks step returned {"findings": []} across all 12 steps after the rename; REQ-cli-058's rationale corrected. Shipped on Leif's recorded 'approve, ship it'. wont-fix as an open bug because the fix landed; the outcome note is the audit trail. GLM orchestrator seat, 2026-12-14. · by unknown agent (hc t1t7)
