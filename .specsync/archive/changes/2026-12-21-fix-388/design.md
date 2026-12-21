---
change: fix-388
artifact: design
---

# Design

One rule decides it: a native change can apply to the session when the project has a
SpecSync configuration and the session records no `no_native_change`
(`checkpoint::native_applies`).

- Gates (REQ-cli-030, REQ-records-008): `Drives::default_with(holds, native)` gives
  `none` when no native change can apply, at `--awaiting-human` and `--move-gate`. At a
  close (`native_step_for`, `gate record`), a gate recorded as driving a native step
  closes as one that drives none when no native change can apply, which covers a gate
  opened before `--no-native-change`.
- Identity (REQ-records-008): `specsync_actor` is `#[serde(default)]`;
  `Human::native_actor` refuses `refused:specsync-actor-missing` where a native step runs
  (gate close, change ship's review, change approve), and `humans::run` checks it too.
- Cases (REQ-cli-009): the shape check allows `requirements = []`; `check_links`, which
  has the project root, requires one when SpecSync is configured.
- Test evidence (REQ-cli-038): with no case referenced and no native change, the latest
  held observation passing counts (`latest_held_passed`).
- Run lines (REQ-cli-076): `change_stage_action` also serves a session no native change
  can apply to, adding plan and accept; plan keeps the fork advisory as its reason.
- Next action (REQ-cli-021): `advance` and `skip` also replace an agent-written next
  action; `back`, iterate and side-stage trips keep it, and a reset's new-cycle guidance
  is kept by every move.

Rejected: replacing the agent's next action on every move, which loses a note across a
bugs side trip; making `specsync_actor` an `Option`, which would touch every native call
site for no behavior difference.
