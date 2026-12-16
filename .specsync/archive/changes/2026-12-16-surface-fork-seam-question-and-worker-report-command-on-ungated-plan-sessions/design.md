---
change: surface-fork-seam-question-and-worker-report-command-on-ungated-plan-sessions
artifact: design
---

# Design

In `src/stage.rs`:
1. In `assess`: change `} else if current == "plan" && session.native_change.is_some() {` to `} else if current == "plan" {` so every open session at `plan` (when no pause, gate, blocker, or refusal applies) receives the advisory fork seam question.
2. In `forward_step`: change `if from == "plan" && to == "build" && session.native_change.is_some() {` to `if from == "plan" && to == "build" {` so every successful `plan -> build` advance prints the advisory stderr worker-report command shape.
3. Both remain purely advisory: no gate reads or refuses on them.
