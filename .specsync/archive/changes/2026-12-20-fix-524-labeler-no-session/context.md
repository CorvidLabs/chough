---
change: fix-524-labeler-no-session
artifact: context
---

# Context

Issue #524: the optional GitHub stage label workflow passes silently when a pull
request introduces no Chough session. `tools/chough-label-prs.sh` ends in a final
`else` branch (no stage chosen, no reason) that prints a bare
`labeled PR #<n>: stage=none`, and `.github/workflows/chough-labels.yml` ignores
the script output, so a pull request that skipped the lifecycle is indistinguishable
in the job log from one whose sessions carry several stages or a non-main stage.

Constraints found while reading the repo:

- REQ-cli-070 requires `.github/workflows/chough-labels.yml` and
  `tools/chough-label-prs.sh` to stay byte-identical to the `integrations/github/`
  template files, and `tests/github_labels.rs` enforces it; both copies change
  together.
- The existing Rust tests assert `stdout.contains("stage=none")`, so the new message
  must keep that substring; the task forbids touching Rust code, and no test change
  is needed.
- The annotation must be a `::warning::`, not a failure: documentation-only pull
  requests stay green (LIFE-33).
- The push-to-main relabel loop labels open pull requests from linked worktrees and
  already tolerates script failure with a warning; it keeps working the same way.
- The label job, label-sync block, seven label rows and the `actions/checkout` pin
  are pinned by REQ-cli-070 and its tests; they stay unchanged.

Prior art: the 2026-11-21 labeler changes (template shipped in #443, applied-label
kept afterwards) declared the same four labeler paths plus a changelog fragment and
a cases file under `--spec cli` without extending the module `files:` list; the
ownership check names only `src/` paths.
