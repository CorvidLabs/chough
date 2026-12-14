# Lesson bundle: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Chough's own output teaches the lifecycle: stage-aware Run lines, passthrough stderr next lines, wrapper-naming ready fix lines, and a missing-delta finding
- **Kind**: BugFix
- **Specs**: cli
- **Paths**: src/stage.rs, src/change.rs, src/ready.rs, src/checkpoint.rs, src/validate.rs, src/native_check.rs, src/evidence.rs, src/doctor.rs, tests, .chough/cases/cli.newcomer-output-clarity.cases.toml, changelog.d, specs/cli, INTENT.md, hi/cli.md
- **Acceptance**: AC1: chough next prints a stage-aware Run: line at intent (criteria referenced), design, and build for a change-carrying session with no open gate. AC2: chough change new and chough change answer print one stderr Next: line on exit 0 (stdout JSON unchanged) pointing at checkpoint --native-change / chough change answer / chough change ready and naming the human-decision wrapper. AC3: ready's fix lines for raw specsync answer/approve name the chough wrapper for human decisions and the agent's own actor for self-driven runs; a missing delta file is reported with its exact path and heading grammar. AC4: no chough-owned output recommends raw specsync change new or raw specsync change status/check where chough wrappers exist.

## Evidence

- Verification commit: `1b8e528f6180260d14dc6b65c85002b80850dea2`
- Base commit: `cea123b9286ff5db3b2390061c76f34f3263797e`
- Verified by: `specsync check --spec cli --spec history --spec records --spec reporting`

## From the change's context.md

# Context

# Context

Stranger-lens dogfood run A (gemini-4-neon, 2026-12-14) surfaced that chough's own output
strands newcomers: no Run: line at intent/design/build, raw specsync command suggestions
in the passthrough, circular ready fix lines. Leif ruled raw approve trusting --actor is
by design; the fix is output-only guidance. Gemini then proposed exact lines grounded in
the source (saved to the vault; digests on the two filed bugs). Leif's program direction:
chough must be amazing for any agent thrown at it (bonsai, qwen, glm locally), with
gemini as advice.

## From the change's testing.md

# Testing

# Testing

Red-first: snapshot/next-text assertions for the stage lines; stderr passthrough lines;
ready fix rewrites; missing-delta finding. Then cargo fmt/clippy/test --locked.

## Requirement evidence

| Requirement | Test |
|---|---|
| REQ-cli-076 | AC1: `tests/next.rs` a_change_carrying_session_gets_a_stage_aware_run_line_at_intent_design_and_build and the `tests/stages.rs` new-cycle pins; AC2: `tests/change.rs` change_new_and_answer_print_one_stderr_next_line_on_success with byte-identical stdout passthrough; AC3: `tests/ready.rs` a_refusal_of_the_approval_dry_run_is_named_with_its_fix and a_missing_delta_file_is_named_with_its_path_and_heading_grammar; AC4: `tests/optional.rs` no_chough_output_recommends_raw_specsync_change_new |

## Where these lessons go

- `specs/cli/cli.3md`
