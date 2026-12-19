## Modified

### REQUIREMENT REQ-cli-078

Chough's own plan-stage output SHALL make the fork pattern discoverable to an agent
that could use it: when `chough next` reaches the plan stage of any open session
(whether change-carrying or ungated / `--no-native-change`), the output SHALL include
the seam question verbatim ("can this slice be cut into a left half and a right half
with no shared file?") and, on the first successful `plan -> build` advance of the
session, the exact worker-report command shape (`chough --root <manager-clone> inbox
add --session <manager-key> --from <name> --kind completed --text "<what finished>"`)
so a manager agent can dispatch without reading the workflow skill. A later re-advance
into build SHALL NOT print the advisory again: the worker-report advisory is once per
session, so a session that goes back to plan and advances again does not print it
twice (#532). The lines SHALL be advisory and SHALL NOT gate any stage advance
(DISC-1). Trace: gemini stranger-lens run B finding 3 (2026-12-14), PR #445's fork
model, pomodoro-weather dogfood run (2026-12-16), #532 (2026-12-19).

#### Acceptance Criteria

- AC1: `chough next` at `plan` prints the seam question on both change-carrying and ungated / `--no-native-change` sessions.
- AC2: The first successful `plan -> build` advance of the session prints the exact `inbox add` command shape on stderr; a later re-advance into build prints nothing.
- AC3: Advisory only — no gate reads or refuses on these lines.
