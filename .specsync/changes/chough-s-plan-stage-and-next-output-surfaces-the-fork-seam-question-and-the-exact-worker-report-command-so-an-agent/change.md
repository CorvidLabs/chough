---
id: chough-s-plan-stage-and-next-output-surfaces-the-fork-seam-question-and-the-exact-worker-report-command-so-an-agent
state: verifying
type: feature
base_commit: ac98726d7f2300e6673c682d00268a3f5aa3f432
---

# Chough's plan-stage and next output surfaces the fork seam question and the exact worker-report command, so an agent that could fork a slice discovers the pattern without reading the skill

## Intent

chough's plan-stage and next output surfaces the fork seam question and the exact worker-report command, so an agent that could fork a slice discovers the pattern without reading the skill

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- AC1: chough next at the plan stage of a change-carrying session prints the seam question verbatim (can this slice be cut into a left half and a right half with no shared file?); AC2: the forked-plan completion path prints the exact worker-report command shape (chough --root <manager-clone> inbox add --session <manager-key> --from <name> --kind completed --text ...); AC3: both lines are advisory — no stage gate reads or refuses on them

## No-spec Rationale

Not applicable
