# Lesson bundle: chough-s-plan-stage-and-next-output-surfaces-the-fork-seam-question-and-the-exact-worker-report-command-so-an-agent

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Chough's plan-stage and next output surfaces the fork seam question and the exact worker-report command, so an agent that could fork a slice discovers the pattern without reading the skill
- **Kind**: Feature
- **Specs**: cli
- **Paths**: src/stage.rs, tests/stages.rs
- **Acceptance**: AC1: chough next at the plan stage of a change-carrying session prints the seam question verbatim (can this slice be cut into a left half and a right half with no shared file?); AC2: the forked-plan completion path prints the exact worker-report command shape (chough --root <manager-clone> inbox add --session <manager-key> --from <name> --kind completed --text ...); AC3: both lines are advisory — no stage gate reads or refuses on them

## Evidence

- Verification commit: `617892dbe4b7118c0d0dcd5c24cb833c6bd85ceb`
- Base commit: `ac98726d7f2300e6673c682d00268a3f5aa3f432`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

Found by gemini stranger-lens run B (2026-12-14, verified): PR #445 shipped the fork
pattern as skill prose only — nothing in chough's runtime output (next, advance
reports) names the seam question or the worker-report command, so an agent that could
fork has no discovery path short of reading the skill files. Leif confirmed the
discovery gap in pi chat and picked fork-discoverability as the next dogfood lane.

Constraints: the pattern itself is prose (PR #445); this change only surfaces it.
Workers in the current batch will dogfood the inbox loop for real, so the exact
command shape matters — copy it verbatim from plan.md.

## From the change's testing.md

# Testing

- cargo test --locked (stages pins: seam question at plan, inbox command on forked
  advance completion, advisory-only)
- cargo fmt --check; cargo clippy --quiet --all-targets -- -D warnings
- cases check

## Where these lessons go

- `specs/cli/cli.3md`
