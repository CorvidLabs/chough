# Lesson bundle: stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements
- **Kind**: Feature
- **Specs**: cli
- **Paths**: src/stage.rs, src/evidence.rs, tests, specs/cli, changelog.d, hi/check.md, INTENT.md
- **Acceptance**: AC1: chough stage advance test->accept refuses (refused:no-test-evidence) when the session records no verification evidence covering the change's linked requirements, with a fix line naming chough cases run / chough evidence add. AC2: with evidence present that covers the linked requirements (verification.json passed:true naming a commit, or recorded evidence rows), the advance behaves exactly as before. AC3: the refusal names which requirements lack coverage. AC4: next's Why: line and the refusal agree — the gate next advertises is the gate the advance enforces; existing tests untouched except pins updated for the new refusal.

## Evidence

- Verification commit: `8c5c27449ecb2ce8750ffacd9091a577713da94a`
- Base commit: `ac98726d7f2300e6673c682d00268a3f5aa3f432`
- Verified by: `specsync check --spec cli --spec history --spec records --spec reporting`

## From the change's context.md

# Context

From the dogfood program (gemini stranger-lens run A, verified in
.chough/bugs/2026-12-14-stage-advance-test-accept-succeeds-with-zero-test-evidence.md):
chough stage advance test->accept succeeds with zero test evidence immediately after
chough next says recorded test evidence is needed before accept. The advertised gate is
not the enforced gate — exactly the class of gap this program exists to close.

Constraints: the advance path must not change for sessions that DO hold covering
evidence; the refusal follows the established refused:* shape with a fix line naming the
evidence path (chough cases run / chough evidence add); HI criterion CHECK-3.

## From the change's testing.md

# Testing

- Unit/integration pins in tests/stages.rs (red first) per the plan's step 1.
- Full suite: cargo test --locked (all binaries).
- Environments: local-macos-arm64; CI linux lane on push.

## Where these lessons go

- `specs/cli/cli.3md`
