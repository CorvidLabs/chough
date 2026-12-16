---
kind: session
id: 2026-12-16-feat-doctor-advisory-checks
aliases: [feat-doctor-advisory-checks]
objective: Add advisory chough doctor checks for placeholder session objectives and ephemeral /tmp paths in open session evidence (REQ-cli-079, DRIVE-24)
intent_scope: ""
modules: []
stage: accept
stage_status: active
iteration: 1
callers: []
native_change: doctor-reports-advisory-findings-for-placeholder-session-objectives-and-ephemeral-tmp-evidence-paths
pr: ""
criteria: [DRIVE-24]
requirements: []
cases: []
design: []
files: []
observations:
  - 2026-12-16-tc-cli-doctor-advisory-placeholder-objective
  - 2026-12-16-tc-cli-doctor-advisory-ephemeral-tmp-path
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
title: Doctor advisory checks for placeholder objectives and temp paths
summary:
  - "Added REQ-cli-079 advisory findings to chough doctor: placeholder_objective (open sessions still holding default objective) and ephemeral_tmp_path (open session evidence files referencing system temp directories). Both are read-only, exit 0, and make no native reads. Verified: tests/doctor.rs 36/36, clippy clean, both new cases passed."
---
# Add advisory chough doctor checks for placeholder session objectives and ephemeral /tmp paths in open session evidence (REQ-cli-079, DRIVE-24)

## Goal

Add advisory chough doctor checks for placeholder session objectives and ephemeral /tmp paths in open session evidence (REQ-cli-079, DRIVE-24)

## Where it stands

## Decisions and why

## What was verified

- [Ran cargo test --locked --test doctor -- --exact doctor_reports_advisory_placeholder_objective_and_exits_zero for TC-cli-doctor-advisory-placeholder-objective: passed (exit 0).](evidence/2026-12-16-tc-cli-doctor-advisory-placeholder-objective.md)
- [Ran cargo test --locked --test doctor -- --exact doctor_reports_advisory_ephemeral_tmp_path_and_exits_zero for TC-cli-doctor-advisory-ephemeral-tmp-path: passed (exit 0).](evidence/2026-12-16-tc-cli-doctor-advisory-ephemeral-tmp-path.md)

## Open threads

## Timeline

- 2026-12-16T15:43:00Z · start · intent → intent · Add advisory chough doctor checks for placeholder session objectives and ephemeral /tmp paths in open session evidence (REQ-cli-079, DRIVE-24) ^t-0bb573
  - revision: cd7447192989a3c98c48f2e87825f171c8da8aaf
  - by: unknown agent (hc t1x6)
- 2026-12-16T15:43:00Z · advance · intent → design · Intent covered by DRIVE-24 and 2026-12-16 dogfood process lessons. ^t-33aebc
  - revision: cd7447192989a3c98c48f2e87825f171c8da8aaf
  - by: unknown agent (hc t1x6)
- 2026-12-16T15:43:00Z · skip · design → plan · CLI doctor advisory findings only; no visual or UI changes. ^t-925b18
  - revision: cd7447192989a3c98c48f2e87825f171c8da8aaf
  - by: unknown agent (hc t1x6)
- 2026-12-16T15:45:18Z · advance · plan → build · Scope approved agent-driven by gemini-4-neon; advancing plan -> build. ^t-61b0fd
  - native_change: doctor-reports-advisory-findings-for-placeholder-session-objectives-and-ephemeral-tmp-evidence-paths
  - gate: native:approved
  - revision: cd7447192989a3c98c48f2e87825f171c8da8aaf
  - by: unknown agent (hc t1x6)
- 2026-12-16T15:48:00Z · advance · build → test · Build complete: src/doctor.rs, tests/doctor.rs, case file, and changelog fragment ready; clippy and tests/doctor.rs 36/36 green. ^t-65c009
  - native_change: doctor-reports-advisory-findings-for-placeholder-session-objectives-and-ephemeral-tmp-evidence-paths
  - gate: native:verifying
  - revision: cd7447192989a3c98c48f2e87825f171c8da8aaf
  - by: unknown agent (hc t1x6)
- 2026-12-16T15:48:01Z · advance · test → accept · Test complete: TC-cli-doctor-advisory-placeholder-objective and TC-cli-doctor-advisory-ephemeral-tmp-path passed and recorded. ^t-c4a5a9
  - native_change: doctor-reports-advisory-findings-for-placeholder-session-objectives-and-ephemeral-tmp-evidence-paths
  - gate: native:verifying
  - revision: cd7447192989a3c98c48f2e87825f171c8da8aaf
  - by: unknown agent (hc t1x6)
