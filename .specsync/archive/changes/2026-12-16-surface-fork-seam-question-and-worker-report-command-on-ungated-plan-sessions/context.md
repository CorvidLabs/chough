---
change: surface-fork-seam-question-and-worker-report-command-on-ungated-plan-sessions
artifact: context
---

# Context

Live dogfooding on `pomodoro-weather` (2026-12-16) revealed that PR #467 gated the fork seam question at `plan` and the worker-report `inbox add` advisory on `session.native_change.is_some()`, so ungated / `--no-native-change` repos never saw either prompt when planning a fork. In addition, `corvid-agent` noted on PR #467 that `REQ-cli-078` still said "when the plan stage completes with a fork decision recorded" even though the implementation prints on every `plan -> build`. This change extends both advisories to ungated sessions and aligns `REQ-cli-078`.
