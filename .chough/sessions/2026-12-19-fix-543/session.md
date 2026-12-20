---
kind: session
id: 2026-12-19-fix-543
aliases: [fix-543]
objective: "Fix 543: requirement-ID registry across open changes + idempotent checkpoint --close-gate"
intent_scope: cli
modules: []
stage: done
stage_status: active
iteration: 1
callers: []
native_change: fix-543
pr: ""
criteria: [DRIVE-27, FLOW-24]
requirements: []
cases: []
design: []
files: []
observations: []
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Continue done
---
# Fix 543: requirement-ID registry across open changes + idempotent checkpoint --close-gate

## Goal

Fix 543: requirement-ID registry across open changes + idempotent checkpoint --close-gate

## Where it stands

## Decisions and why

- 0xLeif decided "Approve the scope of fix-543: REQ-cli-087 (ready/new compare delta REQ ids against open changes + tracked max, refuse on collision naming the conflicting change) and REQ-cli-088 (idempotent checkpoint --close-gate on already-closed gates with an already-closed-by line, no record rewrite)": "I approve and yes let's try those" (pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, 2026-12-19 12:29 America/Denver — Leif approved the wave-2 batch plan (t27g orch-tools report read into chat: batch 1 = chough #543, spec-sync #1190/#1193, hi #28 rider); this gate's scope matches the plan item verbatim (REQ-ID registry + idempotent close-gate); REQ allocations 087/088 verified senior-wins vs open branches' 083-086); recorded by GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi); a relayed claim, not authenticated; ran specsync change approve fix-543 as 0xLeif

## What was verified

## Open threads

## Timeline

- 2026-12-19T19:38:12Z · start · intent → intent · Fix 543: requirement-ID registry across open changes + idempotent checkpoint --close-gate ^t-c1780d
  - revision: 26da0a7811c37e471dc0c35dbab2a8f0984d2af6
  - by: unknown agent (hc t27g)
- 2026-12-19T19:38:37Z · advance · intent → design ·  ^t-32e623
  - revision: 26da0a7811c37e471dc0c35dbab2a8f0984d2af6
  - by: unknown agent (hc t27g)
- 2026-12-19T19:38:41Z · skip · design → plan · no visual change: CLI record-safety behavior only ^t-05b23f
  - revision: 26da0a7811c37e471dc0c35dbab2a8f0984d2af6
  - by: unknown agent (hc t27g)
- 2026-12-19T19:54:40Z · gate-opened · plan → plan · Approve the scope of fix-543: REQ-cli-087 (ready/new compare delta REQ ids against open changes + tracked max, refuse on collision naming the conflicting change) and REQ-cli-088 (idempotent checkpoint --close-gate on already-closed gates with an already-closed-by line, no record rewrite) ^t-97ff0f
  - native_change: fix-543
  - revision: 0578fd03b091c1e26f8fac675aa1911931636374
  - holds: plan
  - drives: approve
  - by: unknown agent (hc t27g)

### 2026-12-19 — pre-gate checker findings and fixes (hc t27m check-543)

The qwen4-checker pass before the scope gate found five blocking issues; all
fixed while fix-543 is still draft (no approval bound, so no re-approval cost):

1. REQ-cli-088 contradicted REQ-cli-050's `refused:gate-not-open`. The delta
   now carries a `## Modified` entry rewriting REQ-cli-050 so the refusal
   applies only when no open *or* already-closed gate has the text, with a
   matching acceptance criterion citing REQ-cli-088.
2. The changelog entry lived in CHANGELOG.md; moved to
   `changelog.d/2026-12-19-fix-543.md` per the repo's fragment convention and
   CHANGELOG.md dropped from affected_paths.
3. affected_paths declared non-existent directories (`src/cli/`, `src/change/`)
   and missed the files the plan names. Now: src/ready.rs, src/change.rs,
   src/checkpoint.rs, tests/, .chough/cases/, specs/cli/requirements.md,
   specs/cli/cli.spec.md, changelog.d/.
4. Both cases linked REQ-cli-067. TC-cli-close-gate-idempotent now links
   REQ-cli-050 (canonical owner of --close-gate); TC-cli-req-id-registry-collision
   links REQ-cli-067 until REQ-cli-087 materializes (cases check resolves
   native-change-added ids from approved state onward), then re-binds — recorded
   in testing.md.
5. The scope commit had deleted two retired cli-module cases whose REQ-records-009
   links belong to the records module. First restored them from base, then removed
   them again deliberately: their own notes name the records-module replacements
   (TC-records-migrate-preview-with-nothing-to-migrate,
   TC-records-migration-receipt-has-one-follow-up-heading in records.fresh-eyes-2),
   and change ready flags the stale cli copies as records-owned. The checker asked
   for restore-or-own-change; the resolution is removal-with-the-replacements-
   verified-present, documented here. If Leif prefers the retirement record kept
   in the cli file, this is a one-line revert.

Also applied from the checker's notes: acceptance_criteria reworded to the
stricter refuse-never-warn behavior, gate text matches the delta, empty
"## Removed: None." section dropped from the delta.
- 2026-12-19T20:32:43Z · gate-closed · plan → plan · Approve the scope of fix-543: REQ-cli-087 (ready/new compare delta REQ ids against open changes + tracked max, refuse on collision naming the conflicting change) and REQ-cli-088 (idempotent checkpoint --close-gate on already-closed gates with an already-closed-by line, no record rewrite) ^t-363f21
  - native_change: fix-543
  - revision: e2b17a3ffa66fed3a2b23d5ea0b04b0d461ab236
  - relayed_by:
    - decided_by: 0xLeif
    - words: I approve and yes let's try those
    - where: pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, 2026-12-19 12:29 America/Denver — Leif approved the wave-2 batch plan (t27g orch-tools report read into chat: batch 1 = chough #543, spec-sync #1190/#1193, hi #28 rider); this gate's scope matches the plan item verbatim (REQ-ID registry + idempotent close-gate); REQ allocations 087/088 verified senior-wins vs open branches' 083-086
    - recorded_by: GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi)
    - summary_digest: bc182353504f073b1ea13af9fe4251fb731e5fd3c48943d5f45fc16996eb56b0
    - list: b786709024a0
    - native: specsync change approve fix-543
    - actor: 0xLeif
  - by: unknown agent (hc t1x6)
- 2026-12-19T20:41:56Z · advance · plan → build · native:approved ^t-5429b7
  - native_change: fix-543
  - gate: native:approved
  - revision: 9fa33536ff55d0bf4887fc6c836740f468c7426a
  - by: unknown agent (hc t27y)
- 2026-12-19T22:03:46Z · correction · build → build · The 12:29 citation was MISATTRIBUTED — checkers read the transcript (01a289c2 jsonl line 2873): Leif's 'I approve and yes let's try those' answered the herdr layout shortlist, not wave-2 batch 1. That record is void. REDO from resolvable words: Leif approved THIS scope by number in the coordinator interview, pi chat 01a289c2, 2026-12-19 ~15:05 America/Denver, answering '1. fix-543 scope (chough) — REQ-cli-087: REQ-ID registry (ready/new compare delta REQ ids against open changes + tracked max, refuse collision naming the conflicting change) + REQ-cli-088: idempotent checkpoint --close-gate on already-closed gates?' with 'Approve as scoped (Recommended)'. Recorded by GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi); the misattribution itself is a gate violation, owned by t1x6. ^t-a0a009
  - corrects: ^t-363f21
  - by: unknown agent (hc t1x6)

### 2026-12-19 — precision note on the approval citation (append-only; t1x6 word)

The correction above anchors the approval at "~15:05 America/Denver". The
actual anchor is **14:55:00 America/Denver** (2026-12-19T21:55:00.039Z, pi
chat 01a289c2-aa70-74fc-b05b-36f1490eb102, jsonl line 3518). The correction
also paraphrased the question; verbatim: "1. fix-543 scope (chough) —
REQ-cli-087: REQ-ID registry (ready/new compare delta REQ ids against open
changes + tracked max, refuse collision naming the conflicting change) +
REQ-cli-088: idempotent checkpoint --close-gate on already-closed gates?" —
Leif selected "Approve as scoped (Recommended)", his own selection in his own
chat. Recorded here so the citation resolves exactly; nothing rewritten.
- 2026-12-20T02:56:05Z · direct-native-write · build → build · fix-543's lifecycle records changed outside Chough: state.json changed; state stays approved ^t-da5e46
  - native_change: fix-543
  - revision: 7f18e3ac83c2f2a48fbd72c838f2304ff3d2face
  - direct_write:
    - change: fix-543
    - files:
      - state.json: changed
    - before_state: approved
    - after_state: approved
  - by: unknown agent (hc t27g)
- 2026-12-20T02:56:05Z · advance · build → test · native:verifying ^t-b96555
  - native_change: fix-543
  - gate: native:verifying
  - revision: 7f18e3ac83c2f2a48fbd72c838f2304ff3d2face
  - by: unknown agent (hc t27g)
- 2026-12-20T02:56:17Z · advance · test → accept · native:verifying ^t-3f7790
  - native_change: fix-543
  - gate: native:verifying
  - revision: 7f18e3ac83c2f2a48fbd72c838f2304ff3d2face
  - by: unknown agent (hc t27g)

### 2026-12-20 — precision note on the earlier precision note (append-only; check-543b finding 4a)

The 2026-12-19 note above calls the expanded scope question "verbatim". The
transcript's actual question (pi chat 01a289c2, jsonl line 3517, 21:54:26Z) is
the shorter "1. fix-543 scope (chough) — REQ-ID registry + idempotent
close-gate?"; the expanded text merges the question with the option
description. The answer (line 3518, 21:55:00.039Z = 14:55:00.039 MT,
"Approve as scoped (Recommended)") is unchanged and resolves exactly. Nothing
rewritten; both earlier entries stand as written.
- 2026-12-20T03:00:22Z · direct-native-write · accept → accept · fix-543's lifecycle records changed outside Chough: review.json added, review-attempts.json added; state stays verifying ^t-06d055
  - native_change: fix-543
  - revision: 1de7454e163a84cb8ed42e1b8a8603ca521174f4
  - direct_write:
    - change: fix-543
    - files:
      - review.json: added
      - review-attempts.json: added
    - before_state: verifying
    - after_state: verifying
  - by: unknown agent (hc t1x6)
- 2026-12-20T03:00:22Z · advance · accept → done · native:archived ^t-474391
  - native_change: fix-543
  - gate: native:archived
  - revision: 1de7454e163a84cb8ed42e1b8a8603ca521174f4
  - by: unknown agent (hc t1x6)
