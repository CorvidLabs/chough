---
kind: session
id: 2026-12-19-fix-543
aliases: [fix-543]
objective: "Fix 543: requirement-ID registry across open changes + idempotent checkpoint --close-gate"
intent_scope: cli
modules: []
stage: plan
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
waiting_on_human:
  - gate: "Approve the scope of fix-543: REQ-cli-087 (ready/new compare delta REQ ids against open changes + tracked max, refuse on collision naming the conflicting change) and REQ-cli-088 (idempotent checkpoint --close-gate on already-closed gates with an already-closed-by line, no record rewrite)"
    holds: plan
    drives: approve
    opened: 2026-12-19T19:54:40Z
run_consents: []
next: Waiting for scope approval of fix-543
---
# Fix 543: requirement-ID registry across open changes + idempotent checkpoint --close-gate

## Goal

Fix 543: requirement-ID registry across open changes + idempotent checkpoint --close-gate

## Where it stands

## Decisions and why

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
