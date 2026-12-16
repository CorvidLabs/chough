---
kind: session
id: 2026-12-16-feat-doctor-advisory-checks
aliases: [feat-doctor-advisory-checks]
objective: Add advisory chough doctor checks for placeholder session objectives and ephemeral /tmp paths in open session evidence (REQ-cli-079, DRIVE-24)
stage: done
stage_status: archived
iteration: 1
native_change: doctor-reports-advisory-findings-for-placeholder-session-objectives-and-ephemeral-tmp-evidence-paths
criteria: [DRIVE-24]
observations:
  - 2026-12-16-tc-cli-doctor-advisory-placeholder-objective
  - 2026-12-16-tc-cli-doctor-advisory-ephemeral-tmp-path
title: Doctor advisory checks for placeholder objectives and temp paths
summary:
  - "Added REQ-cli-079 advisory findings to chough doctor: placeholder_objective (open sessions still holding default objective) and ephemeral_tmp_path (open session evidence files referencing system temp directories). Both are read-only, exit 0, and make no native reads. Verified: tests/doctor.rs 36/36, clippy clean, both new cases passed."
closed: 2026-12-16
outcome: done
---
# Add advisory chough doctor checks for placeholder session objectives and ephemeral /tmp paths in open session evidence (REQ-cli-079, DRIVE-24)

## Goal

Add advisory chough doctor checks for placeholder session objectives and ephemeral /tmp paths in open session evidence (REQ-cli-079, DRIVE-24)

## Where it stands

## Decisions and why

## What was verified

- Ran cargo test --locked --test doctor -- --exact doctor_reports_advisory_placeholder_objective_and_exits_zero for TC-cli-doctor-advisory-placeholder-objective: passed (exit 0). - 746733527a4e; limits: outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected; inherited environment variables were not recorded ^2026-12-16-tc-cli-doctor-advisory-placeholder-objective
- Ran cargo test --locked --test doctor -- --exact doctor_reports_advisory_ephemeral_tmp_path_and_exits_zero for TC-cli-doctor-advisory-ephemeral-tmp-path: passed (exit 0). - 45278eac627b; limits: outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected; inherited environment variables were not recorded ^2026-12-16-tc-cli-doctor-advisory-ephemeral-tmp-path

## Bugs

None.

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
- 2026-12-16T15:50:02Z · direct-native-write · accept → accept · doctor-reports-advisory-findings-for-placeholder-session-objectives-and-ephemeral-tmp-evidence-paths's lifecycle records changed outside Chough: state.json removed, approvals.json removed, verification.json removed, verification-attempts.json removed; state verifying → none ^t-dab55d
  - native_change: doctor-reports-advisory-findings-for-placeholder-session-objectives-and-ephemeral-tmp-evidence-paths
  - revision: bbf5817e739c881f42e37f1a34f56a2441177d6e
  - direct_write:
    - change: doctor-reports-advisory-findings-for-placeholder-session-objectives-and-ephemeral-tmp-evidence-paths
    - files:
      - state.json: removed
      - approvals.json: removed
      - verification.json: removed
      - verification-attempts.json: removed
    - before_state: verifying
    - after_state: none
  - by: unknown agent (hc t1x6)
- 2026-12-16T15:50:02Z · advance · accept → done · Agent-driven implementation review pass by gemini-4-neon per Leif 2026-12-15 dogfood self-ship ruling; native change verified, reviewed, and archived. Verdict: pass. ^t-cb4340
  - native_change: doctor-reports-advisory-findings-for-placeholder-session-objectives-and-ephemeral-tmp-evidence-paths
  - gate: native:archived
  - revision: bbf5817e739c881f42e37f1a34f56a2441177d6e
  - by: unknown agent (hc t1x6)

Closed 2026-12-16: done.

## Receipts

```yaml
receipts:
  - id: 2026-12-16-tc-cli-doctor-advisory-placeholder-objective
    claim: "Ran cargo test --locked --test doctor -- --exact doctor_reports_advisory_placeholder_objective_and_exits_zero for TC-cli-doctor-advisory-placeholder-objective: passed (exit 0)."
    result: passed
    command: cargo test --locked --test doctor -- --exact doctor_reports_advisory_placeholder_objective_and_exits_zero
    revision: cd7447192989a3c98c48f2e87825f171c8da8aaf
    environment: local
    content: 0af16b384aa57e72965d0742863c3d9e567f3b2933707dd9b35dc5d1b5563362
    fingerprint: sha256:746733527a4ed62852799856c5759810fdf2fb51c0f7ea92206c67eb35346d9b
    case: TC-cli-doctor-advisory-placeholder-objective
    case_digest: 6a6cc24acb081d0015456d4fac9921c9a598c32303d122e996cd65e87245fb65
    criteria: DRIVE-24
    requirements: REQ-cli-079
    limitations: outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected; inherited environment variables were not recorded
    observed: 2026-12-16T15:47:33Z
    duration_seconds: 1
    actor: unknown agent (hc t1x6)
  - id: 2026-12-16-tc-cli-doctor-advisory-ephemeral-tmp-path
    claim: "Ran cargo test --locked --test doctor -- --exact doctor_reports_advisory_ephemeral_tmp_path_and_exits_zero for TC-cli-doctor-advisory-ephemeral-tmp-path: passed (exit 0)."
    result: passed
    command: cargo test --locked --test doctor -- --exact doctor_reports_advisory_ephemeral_tmp_path_and_exits_zero
    revision: cd7447192989a3c98c48f2e87825f171c8da8aaf
    environment: local
    content: 0af16b384aa57e72965d0742863c3d9e567f3b2933707dd9b35dc5d1b5563362
    fingerprint: sha256:45278eac627b73a247a2acb429bab625554c4613330edc2b6389eb44fde7adf1
    case: TC-cli-doctor-advisory-ephemeral-tmp-path
    case_digest: 56ed1a8b62b79ca1e222349de62b49edeb470f316669ee1612dd45957cd31d3b
    criteria: DRIVE-24
    requirements: REQ-cli-079
    limitations: outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected; inherited environment variables were not recorded
    observed: 2026-12-16T15:47:35Z
    duration_seconds: 1
    actor: unknown agent (hc t1x6)
```
