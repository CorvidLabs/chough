---
kind: session
id: 2026-12-19-fix-524-labeler-no-session
aliases: [fix-524-labeler-no-session]
objective: "Fix #524: labeler must distinguish a PR with no Chough session from a session with no stage, and the workflow must warn"
intent_scope: ""
modules: []
stage: test
stage_status: active
iteration: 1
callers: []
native_change: fix-524-labeler-no-session
pr: ""
criteria: [LIFE-33]
requirements: []
cases: []
design: []
files: []
observations:
  - 2026-12-19-tc-cli-no-session-pr-reports-reason
  - 2026-12-19-tc-cli-labeler-existing-stage-behavior-unchanged
  - 2026-12-19-tc-cli-labeler-installed-copies-stay-identical
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
---
# Fix #524: labeler must distinguish a PR with no Chough session from a session with no stage, and the workflow must warn

## Goal

Fix #524: labeler must distinguish a PR with no Chough session from a session with no stage, and the workflow must warn

## Where it stands

## Decisions and why

- Scope approval recorded at the session gate by the coordinator on Leif's verbatim pi-chat words: 0xLeif decided "Approve the scope of fix-524-labeler-no-session": "ok i approve all", citation: pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, message 'ok i approve all', 2026-12-18 18:23 America/Denver; recorded by GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi) at 2026-12-19T01:25:46Z through chough checkpoint --close-gate, whose passthrough drives the native approval as the relayed actor; no direct specsync change approve was run by hand; a relayed claim, not authenticated

## What was verified

- [Ran bash -c set -euo pipefail\nt="$(mktemp -d)"\ntrap "rm -rf $t" EXIT\ngit -C "$t" init -q -b main\ngit -C "$t" -c user.name=fixture -c user.email=none commit -q --allow-empty -m base\nif out="$(tools/chough-label-prs.sh 7 "$t" 2>/dev/null)"; then rc=0; else rc=$?; fi\nprintf "%s\n" "$out"\nprintf "exit=%s\n" "$rc"\n\[\[ "$rc" == 0 \]\]\n\[\[ "$out" == *"stage=none (no Chough session in this PR)"* \]\] for TC-cli-no-session-pr-reports-reason: passed (exit 0).](evidence/2026-12-19-tc-cli-no-session-pr-reports-reason.md)
- [Ran cargo test --locked --test github_labels -- --exact the_script_labels_one_main_stage_and_refuses_anything_else for TC-cli-labeler-existing-stage-behavior-unchanged: passed (exit 0, tests run 1).](evidence/2026-12-19-tc-cli-labeler-existing-stage-behavior-unchanged.md)
- [Ran cargo test --locked --test github_labels -- --exact the_template_follows_the_main_stages_and_chough_runs_that_copy for TC-cli-labeler-installed-copies-stay-identical: passed (exit 0, tests run 1).](evidence/2026-12-19-tc-cli-labeler-installed-copies-stay-identical.md)

## Open threads

## Timeline

- 2026-12-19T00:14:02Z · start · intent → intent · Fix #524: labeler must distinguish a PR with no Chough session from a session with no stage, and the workflow must warn ^t-13cbbd
  - revision: 9f166141ccb5afbfe79a7a7dad66a8f3d55715ee
  - by: unknown agent (hc t261)
- 2026-12-19T00:22:55Z · gate-opened · intent → intent · Approve the scope of fix-524-labeler-no-session ^t-743eaa
  - native_change: fix-524-labeler-no-session
  - revision: 9f166141ccb5afbfe79a7a7dad66a8f3d55715ee
  - holds: plan
  - drives: approve
  - by: unknown agent (hc t261)
- 2026-12-19T01:25:46Z · gate-closed · intent → intent · Approve the scope of fix-524-labeler-no-session ^t-ccd85d
  - native_change: fix-524-labeler-no-session
  - revision: a83f5d8591208437f986a3ec38fef174ccd6f728
  - relayed_by:
    - decided_by: 0xLeif
    - words: ok i approve all
    - where: pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, message 'ok i approve all', 2026-12-18 18:23 America/Denver
    - recorded_by: GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi)
    - native: specsync change approve fix-524-labeler-no-session
    - actor: 0xLeif
  - by: unknown agent (hc t1x6)
- 2026-12-19T01:30:39Z · advance · intent → design ·  ^t-78e830
  - native_change: fix-524-labeler-no-session
  - revision: a83f5d8591208437f986a3ec38fef174ccd6f728
  - by: unknown agent (hc t261)
- 2026-12-19T01:30:39Z · advance · design → plan ·  ^t-45e112
  - native_change: fix-524-labeler-no-session
  - revision: a83f5d8591208437f986a3ec38fef174ccd6f728
  - by: unknown agent (hc t261)
- 2026-12-19T01:31:31Z · advance · plan → build · native:approved ^t-456b11
  - native_change: fix-524-labeler-no-session
  - gate: native:approved
  - revision: a83f5d8591208437f986a3ec38fef174ccd6f728
  - by: unknown agent (hc t261)
- 2026-12-19T02:25:30Z · advance · build → test · native:verifying ^t-fabcea
  - native_change: fix-524-labeler-no-session
  - gate: native:verifying
  - revision: bc3d60ca9573e5af8ee63a4c9d8a146554c03b6b
  - by: unknown agent (hc t261)
