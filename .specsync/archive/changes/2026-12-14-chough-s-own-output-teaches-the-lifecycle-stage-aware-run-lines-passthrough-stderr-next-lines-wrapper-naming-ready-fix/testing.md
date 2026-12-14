---
change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
artifact: testing
---

# Testing

# Testing

Red-first: snapshot/next-text assertions for the stage lines; stderr passthrough lines;
ready fix rewrites; missing-delta finding. Then cargo fmt/clippy/test --locked.

## Requirement evidence

| Requirement | Test |
|---|---|
| REQ-cli-076 | AC1: `tests/next.rs` a_change_carrying_session_gets_a_stage_aware_run_line_at_intent_design_and_build and the `tests/stages.rs` new-cycle pins; AC2: `tests/change.rs` change_new_and_answer_print_one_stderr_next_line_on_success with byte-identical stdout passthrough; AC3: `tests/ready.rs` a_refusal_of_the_approval_dry_run_is_named_with_its_fix and a_missing_delta_file_is_named_with_its_path_and_heading_grammar; AC4: `tests/optional.rs` no_chough_output_recommends_raw_specsync_change_new |
