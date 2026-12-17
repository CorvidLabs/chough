---
kind: session
id: 2026-12-17-doctor-tmp-path-relative
aliases: [doctor-tmp-path-relative]
objective: Stop chough doctor's ephemeral_tmp_path advisory from flagging project-relative paths such as ./tmp/ or target/tmp/; only absolute system temp roots count
stage: done
stage_status: archived
iteration: 1
native_change: ephemeral-tmp-path-ignores-project-relative-tmp-folders
criteria: [DRIVE-24]
cases: [TC-cli-doctor-tmp-path-relative]
observations: [2026-12-17-tc-cli-doctor-tmp-path-relative]
title: ephemeral_tmp_path ignores relative tmp folders
summary:
  - "The ephemeral_tmp_path doctor advisory counts a system temp root only where it starts a path, so project-relative tmp folders under the project or target are no longer reported (REQ-cli-079). Verified: red-first test, doctor 37/37, case TC-cli-doctor-tmp-path-relative passed."
closed: 2026-12-17
outcome: done
---
# Stop chough doctor's ephemeral_tmp_path advisory from flagging project-relative paths such as ./tmp/ or target/tmp/; only absolute system temp roots count

## Goal

Stop chough doctor's ephemeral_tmp_path advisory from flagging project-relative paths such as ./tmp/ or target/tmp/; only absolute system temp roots count

## Where it stands

## Decisions and why

- Kyntrin decided "Implementation review of ephemeral-tmp-path-ignores-project-relative-tmp-folders": "Aprovar #482" (Claude project thread decision card, 2026-12-17 01:19:40 UTC, answering 'Aprova o review de implementação do #482 (ephemeral_tmp_path com caminhos relativos)?'; relayed by the project coordinator session); recorded by claude-code-trlcg; a relayed claim, not authenticated; ran specsync change review ephemeral-tmp-path-ignores-project-relative-tmp-folders as Kyntrin with verdict pass

## What was verified

- Ran cargo test --locked --test doctor -- --exact doctor_ephemeral_tmp_path_ignores_project_relative_tmp_folders for TC-cli-doctor-tmp-path-relative: passed (exit 0). - 2d8bae0a5462; limits: outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected; inherited environment variables were not recorded ^2026-12-17-tc-cli-doctor-tmp-path-relative

## Bugs

None.

## Open threads

## Timeline

- 2026-12-17T00:58:29Z · start · intent → intent · Stop chough doctor's ephemeral_tmp_path advisory from flagging project-relative paths such as ./tmp/ or target/tmp/; only absolute system temp roots count ^t-56720b
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T00:58:29Z · advance · intent → design · Intent held by DRIVE-24 and REQ-cli-079; a false-positive fix found in the audit of #472 ^t-d959cf
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T00:58:29Z · skip · design → plan · CLI JSON output only; no visuals ^t-8c94d4
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T00:59:05Z · advance · plan → build · native:approved ^t-7d3534
  - native_change: ephemeral-tmp-path-ignores-project-relative-tmp-folders
  - gate: native:approved
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T01:01:04Z · advance · build → test · native:approved ^t-9b36f8
  - native_change: ephemeral-tmp-path-ignores-project-relative-tmp-folders
  - gate: native:approved
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T01:01:11Z · advance · test → accept · native:approved ^t-745c4c
  - native_change: ephemeral-tmp-path-ignores-project-relative-tmp-folders
  - gate: native:approved
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T01:01:11Z · gate-opened · accept → accept · Implementation review of ephemeral-tmp-path-ignores-project-relative-tmp-folders ^t-e4993f
  - native_change: ephemeral-tmp-path-ignores-project-relative-tmp-folders
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - holds: accept
  - drives: review
  - by: claude-code (hc trlcg)
- 2026-12-17T01:24:29Z · gate-closed · accept → accept · Implementation review of ephemeral-tmp-path-ignores-project-relative-tmp-folders ^t-5665e2
  - native_change: ephemeral-tmp-path-ignores-project-relative-tmp-folders
  - revision: 88fb32ddcb458c11a9924fc108241e0dfcb9d49e
  - relayed_by:
    - decided_by: Kyntrin
    - words: Aprovar #482
    - where: Claude project thread decision card, 2026-12-17 01:19:40 UTC, answering 'Aprova o review de implementação do #482 (ephemeral_tmp_path com caminhos relativos)?'; relayed by the project coordinator session
    - recorded_by: claude-code-trlcg
    - native: specsync change review ephemeral-tmp-path-ignores-project-relative-tmp-folders
    - actor: Kyntrin
  - by: claude-code (hc trlcg)
- 2026-12-17T01:24:30Z · advance · accept → done · native:archived ^t-f0907f
  - native_change: ephemeral-tmp-path-ignores-project-relative-tmp-folders
  - gate: native:archived
  - revision: 88fb32ddcb458c11a9924fc108241e0dfcb9d49e
  - by: claude-code (hc trlcg)

Closed 2026-12-17: done.

## Receipts

```yaml
receipts:
  - id: 2026-12-17-tc-cli-doctor-tmp-path-relative
    claim: "Ran cargo test --locked --test doctor -- --exact doctor_ephemeral_tmp_path_ignores_project_relative_tmp_folders for TC-cli-doctor-tmp-path-relative: passed (exit 0)."
    result: passed
    command: cargo test --locked --test doctor -- --exact doctor_ephemeral_tmp_path_ignores_project_relative_tmp_folders
    revision: 091fe723c20c14911e7a9cb285024a4586b6f174
    environment: local
    content: f820a169f2e1a9f3a7c130af542b8b2132d18ce97433e45fc52c5a5c12f90870
    fingerprint: sha256:2d8bae0a546291028734d0ddc923d1f2f5d1211b51dc94eb27433e589dfdd8cc
    case: TC-cli-doctor-tmp-path-relative
    case_digest: 7a3027a783da617f3379e661bd8c1384eeedf6a731ff9d52f42067bfd78d42a9
    criteria: DRIVE-24
    requirements: REQ-cli-079
    limitations: outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected; inherited environment variables were not recorded
    observed: 2026-12-17T01:01:10Z
    duration_seconds: 0
    actor: claude-code (hc trlcg)
```
