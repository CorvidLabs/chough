# Lesson bundle: fix-388

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 388
- **Kind**: BugFix
- **Specs**: cli, records
- **Paths**: src/humans.rs, src/checkpoint.rs, src/gates.rs, src/change.rs, src/cases.rs, src/stage.rs, tests/without_specsync.rs, tests/checkpoint.rs, tests/humans.rs, tests/next.rs, tests/stages.rs, docs/cli.md, specs/records/records.spec.md, changelog.d/2026-12-21-fix-388.md, .chough/cases/cli.without-specsync.cases.toml, .chough/cases/records.without-specsync.cases.toml
- **Acceptance**: Without a SpecSync configuration or with no_native_change recorded: gates drive none by default and close as the human; a human with no specsync_actor closes such gates, and a native step as them is refused as refused:specsync-actor-missing; a case may link no requirement; a passing evidence add counts at test; next shows Run lines at plan, build and accept; a forward move replaces an agent-written next action and back keeps it. Seven tests in tests/without_specsync.rs, red then green.

## Evidence

- Verification commit: `647cbc976e93c17fa43cecfa84ff25cc1331a4a6`
- Base commit: `b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc`
- Verified by: `specsync check --spec cli --spec records`

## From the change's context.md

# Context

The 0.6.2 candidate swarm (s9, fresh eyes, 2026-11-18) ran Chough in a project without
SpecSync and found it built around SpecSync:

- F2: a gate at plan defaulted to `drives approve`; after `--no-native-change` the
  human's `--close-gate` was refused (`refused:no-native-change`), and the only way out,
  `--no-native`, made `next` read the approval as a request for changes. Accept was the
  same.
- F3: cases were unusable: `requirements = []` was refused, and at test `next` kept
  saying `Run: chough cases run` after a passing `evidence add`.
- F11: the identity file required `specsync_actor` even without SpecSync.
- F12: `next` said `Continue plan/build` with no Run line, and a custom
  `--next-action` carried over stage moves.

Leif approved this scope on 2026-12-21 ("yes approve all of them, keep going"), after
#434 merged, since both modify REQ-records-008.

## From the change's design.md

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

## From the change's testing.md

# Testing

- `tests/without_specsync.rs`: seven tests, bound to TC-cli-gates-drive-nothing-without-specsync,
  TC-cli-cases-without-specsync, TC-cli-manual-evidence-counts-without-a-native-change,
  TC-cli-run-lines-without-specsync, TC-cli-forward-move-replaces-the-agents-next-action,
  TC-records-no-native-change-closes-a-scope-gate and TC-records-specsync-actor-missing;
  each run red on the unfixed source first, then green.
- Existing tests that pinned the old behavior are updated on purpose: the #506 move-gate
  tests run in a SpecSync project; the agent-written next action is replaced by a
  forward move; the identity unit test accepts a person with no actor.
- The full `fledge lanes run verify`.

## Where these lessons go

- `specs/cli/cli.3md`
- `specs/records/context.md`
