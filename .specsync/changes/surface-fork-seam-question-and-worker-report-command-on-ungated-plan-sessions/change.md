---
id: surface-fork-seam-question-and-worker-report-command-on-ungated-plan-sessions
state: verifying
type: bug_fix
base_commit: 091fe723c20c14911e7a9cb285024a4586b6f174
---

# Surface fork seam question and worker-report command on ungated plan sessions

## Intent

surface fork seam question and worker-report command on ungated plan sessions

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- chough next at plan prints the fork seam question verbatim on both change-carrying and ungated/--no-native-change sessions, and plan -> build prints the advisory worker-report inbox add command on stderr for both; REQ-cli-078 wording aligns with unconditional plan -> build.

## No-spec Rationale

Not applicable
