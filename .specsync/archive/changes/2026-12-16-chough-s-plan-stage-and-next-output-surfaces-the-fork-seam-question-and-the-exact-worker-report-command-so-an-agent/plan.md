---
change: chough-s-plan-stage-and-next-output-surfaces-the-fork-seam-question-and-the-exact-worker-report-command-so-an-agent
artifact: plan
---

# Plan

## Approach

Chough's own output points at the fork pattern; the pattern itself stays in skill
prose (PR #445). Two insertion points in `src/stage.rs`: next's plan-stage advice
branch (assess()) prints the seam question verbatim plus a pointer to the skill's
Fork section; forward_step's plan→build success path prints the exact worker-report
command shape (the inbox add line from plan.md) as an advisory Next:-style line.

## Out of scope

No new CLI flags, no gates, no spec-text changes beyond the delta, no docs pages.
Whether a session actually forks stays the agent's judgment.

## Steps

1. Pin first in tests/stages.rs: plan-stage next output contains the seam question;
   forked-plan advance output contains the inbox add command shape; the lines are
   advisory (no gate reads them).
2. Implement in src/stage.rs (assess plan branch; forward_step plan→build success).
3. Checks: cargo fmt --check, clippy -D warnings, cargo test --locked, cases check.

## Risks

Output-width churn in next's plan-stage Why/Run block (keep the lines short and
advisory); stale skill-text drift (copy verbatim, add a comment naming plan.md as the
source of truth).

## Constraints consulted

REQ-cli-076 (chough's output teaches the lifecycle); gemini run B finding 3; Leif's
2026-12-15 ruling (self-driven dogfood, agent actors).
