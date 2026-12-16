## Added

### REQUIREMENT REQ-cli-078

Chough's own plan-stage output SHALL make the fork pattern discoverable to an agent
that could use it: when `chough next` or the plan-stage advance report reaches the
plan stage of a change-carrying session, the output SHALL include the seam question
verbatim ("can this slice be cut into a left half and a right half with no shared
file?") and, when the plan stage completes with a fork decision recorded, the exact
worker-report command shape (`chough --root <manager-clone> inbox add --session
<manager-key> --from <name> --kind completed --text "<what finished>"`) so a manager
agent can dispatch without reading the workflow skill. The lines SHALL be advisory
and SHALL NOT gate any stage advance (DISC-1). Trace: gemini stranger-lens run B
finding 3 (2026-12-14), PR #445's fork model.

#### Acceptance Criteria

- AC1: next at plan prints the seam question.
- AC2: the forked-plan completion path prints the exact inbox add command shape.
- AC3: advisory only — no gate reads or refuses on these lines.
