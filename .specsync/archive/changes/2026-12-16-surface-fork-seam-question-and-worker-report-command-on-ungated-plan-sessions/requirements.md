---
change: surface-fork-seam-question-and-worker-report-command-on-ungated-plan-sessions
artifact: requirements
---

# Requirements

Modifies `REQ-cli-078` in `specs/cli/requirements.md` via `deltas/cli.md` so the fork seam question at `plan` and the worker-report `inbox add` command on `plan -> build` apply to ungated / `--no-native-change` sessions as well as change-carrying sessions, and aligns the wording with unconditional `plan -> build`.
