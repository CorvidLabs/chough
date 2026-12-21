---
kind: evidence
id: 2026-12-21-tc-cli-run-lines-without-specsync
aliases: []
claim: "Ran cargo test --locked --test without_specsync -- --exact next_shows_a_run_line_at_plan_build_and_accept_without_specsync for TC-cli-run-lines-without-specsync: failed (exit 101, tests run 1)."
result: failed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-run-lines-without-specsync]
case_digest: [1a4724969a04f7199d0f2c3fa9f55fdd990cc4c3c22c6db9b0a707f484fd6a61]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - without_specsync
  - "--"
  - "--exact"
  - next_shows_a_run_line_at_plan_build_and_accept_without_specsync
exit_code: 101
tests_run: 1
duration_seconds: 0
revision: b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc
content: 5ad65f0993540fd7524d10e65973793359c1f05e2536954181b403952ac5c2e8
environment: local-macos-arm64
fingerprint: sha256:1fb5e24a5f1c416abaebf8e2e7737db1d14f21b2362a837f422a0eb274c027c8
criteria: [LIFE-4]
requirements: [REQ-cli-076]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:49:44Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test without_specsync -- --exact next_shows_a_run_line_at_plan_build_and_accept_without_specsync for TC-cli-run-lines-without-specsync: failed (exit 101, tests run 1).**

Recorded as failed in local-macos-arm64 at revision b7c0f0231d66, observed 2026-12-21T21:49:44Z. The raw log stays in the machine-local store.

## Key failing lines

- ---- next_shows_a_run_line_at_plan_build_and_accept_without_specsync stdout ----
- thread 'next_shows_a_run_line_at_plan_build_and_accept_without_specsync' (2358404470) panicked at tests/without_specsync.rs:303:9:
- plan: Objective: Ship a focused change
- Stage: plan (active, iteration 1)
- Native change: none recorded
-   Approved deltas: not checked: no native lifecycle
- Next: Continue plan: Read scoped intent and native status, then choose the next action within the authorized scope.
-   Why: No gate, human decision or blocking bug stops the current stage. Advisory: can this slice be cut into a left half and a right half with no shared file? If it can, one manager spawns two workers and each reports into the manager's checkout; the Fork section of `.agents/skills/chough-workflow/references/plan.md` is the source of truth, and no gate reads this line.
- Gate to build: ungated:not-configured
-   No native SpecSync configuration; this transition is not gated by a native lifecycle.
- Human gates: none
- Blockers: none
- Open questions: none
- Blocking bugs: none (0 other open; chough bug list)
- Observations needing attention: none
-   0 referenced current, 0 unreferenced.
- Decisions: none
- Last failure: none
- Lesson sources (1 of 1 modules):
- test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 6 filtered out; finished in 0.72s
