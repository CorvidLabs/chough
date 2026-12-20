---
change: fix-524-labeler-no-session
artifact: testing
---

# Testing

The task forbids touching Rust code; `tests/github_labels.rs` already covers the
contract and must keep passing unchanged, because its assertions are
`stdout.contains("stage=none")` and byte-identity of the two copies, both of which
the fix preserves.

Checks for the fix, run on the real paths:

1. `bash -n tools/chough-label-prs.sh` (and the template copy) exits 0.
2. Local dry-run of the script against a scratch PR-less fixture, no GitHub API:
   a temporary git repository on `main` with no `.chough/` session files and no
   remote; every `gh` call in the script is guarded by `|| true` or only runs when
   a label change is due, so with no session the script reaches the final branch
   offline. Before the fix it prints `labeled PR #7: stage=none`; after the fix it
   prints `labeled PR #7: stage=none (no Chough session in this PR)` and exits 0.
   The same fixture with one session at `build` still prints `stage=build`, proving
   the old input still passes.
3. The workflow YAML parses (`python3 -c "import yaml; yaml.safe_load(...)"`), and
   the `run:` block's bash parses (`bash -n` on the extracted script body).
4. `cargo test --test github_labels` passes unchanged (the repo's own check for the
   labeler contract; it needs no network).
5. `fledge run fmt`, `fledge run test`, `fledge run lint` pass before the review
   gate, per the repo's AGENTS.md.

The failing-first evidence for REQ-cli-083 is check 2 run before the script change
(the reason string is absent) and after it (present); the cases file added at the
test stage binds the acceptance criteria.
