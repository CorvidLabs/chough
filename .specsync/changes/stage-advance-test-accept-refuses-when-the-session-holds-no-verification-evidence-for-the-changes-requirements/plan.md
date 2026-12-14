---
change: stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements
artifact: plan
---

# Plan

## Approach

In the stage-advance path (src/stage.rs), at the test->accept boundary, gather the
change's linked requirements (from the materialized spec bindings the change already
carries) and check the session's verification records: a passed verification naming a
commit that covers those requirements, or recorded evidence rows covering them. Absent
coverage, refuse with refused:no-test-evidence, listing the uncovered requirement ids
and a fix line naming chough cases run / chough evidence add.

## Steps

1. Red-first pins in tests/stages.rs: refusal with zero evidence (naming uncovered requirements); advance unchanged with covering verification; advance unchanged with covering evidence rows; next's Why and the refusal agree.
2. Implement the check in the advance path (src/stage.rs, plus whatever evidence-coverage lookup src/evidence.rs already exposes).
3. fmt + clippy + cargo test --locked full suite.
4. chough change check --no-commit, commit, committing check; review lane; ship on Leif's word.

## Out of scope

Enforcing evidence at other stage boundaries (design->plan, plan->build); changing
verification.json's shape; the inbox/attribution bugs (separate changes).

## Risks

- Over-refusing: a change with requirements covered only by cases (not verification.json) must still pass — the coverage check reads both sources per the SHALL.
- Requirement-binding lookups on unmaterialized changes: refuse-with-names is the honest fallback (the delta names the requirements).

## Constraints consulted

Bug file 2026-12-14-stage-advance-test-accept-succeeds-with-zero-test-evidence; gemini
run C's design note on evidence-path fix lines; CHECK-3.
