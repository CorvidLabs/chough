---
id: 2026-12-14-fix-the-linux-verify-lane-leak-check-false-positive-by
title: Fix the Linux verify lane leak-check false-positive by renaming the…
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-14
time: 2026-12-14T00:47:30Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-13-linux-lane-leak-false-positive.md
  - .specsync/archive/changes/2026-12-14-the-linux-test-container-runs-as-a-user-that-does-not-collide-with-the-leak-tests-example-username-so-the-verify-lane-s/
record: .chough/archive/sessions/2026-12-13-linux-lane-leak-false-positive.md
actor:
  - terminal: t1t7
---
# Fix the Linux verify lane leak-check false-positive by renaming the…

Fix the Linux verify lane leak-check false-positive by renaming the test container user (REQ-cli-058) to one that does not collide with the username the leak tests use as an example, and correcting the contract rationale that wrongly claims the name matches the macOS checkout account

Why: 0xLeif decided "Scope approval for the Linux-lane leak false-positive fix: rename the test container user (REQ-cli-058) from dev to choughci, keeping uid 501, and correct the false rationale in tools/linux/Dockerfile and README that claims the name matches the macOS checkout account.

Verified: The Linux verify lane passes on the renamed choughci container user: all 12 steps green and the leaks step returned findings:[] where it previously reported a user-name finding on the…

Read more: [the story](../../.chough/archive/sessions/2026-12-13-linux-lane-leak-false-positive.md) · [the archived change](../../.specsync/archive/changes/2026-12-14-the-linux-test-container-runs-as-a-user-that-does-not-collide-with-the-leak-tests-example-username-so-the-verify-lane-s/)
