---
change: fix-524-labeler-no-session
artifact: design
---

# Design

Two files, each changed in both the installed copy and its `integrations/github/`
template so REQ-cli-070's byte-identity holds.

## `tools/chough-label-prs.sh`

In the final `else` branch (stage empty, reason empty), set
`reason="no Chough session in this PR"` and print
`labeled PR #$PR: stage=none ($reason)`, which reads
`labeled PR #<n>: stage=none (no Chough session in this PR)`. Exit code stays 0 and
no label is applied, so REQ-cli-070's existing acceptance criteria are untouched.
The other `stage=none` reasons (multiple distinct stages, a stage outside the main
line, an undeterminable merge base) keep their current text.

## `.github/workflows/chough-labels.yml`

Both invocation sites capture the script output instead of letting it stream:

- Pull request event: `out="$(./tools/chough-label-prs.sh <pr>)"` still runs under
  `set -euo pipefail`, so a script failure still fails the step as before; on
  success the output is printed and, when it contains
  `stage=none (no Chough session in this PR)`, the step echoes
  `::warning::PR #<n> introduced no Chough session — the lifecycle process was
  skipped or the session files are missing`.
- Push-to-main relabel loop: same capture inside the existing `if !` guard, so a
  failed labeling still warns `labeling PR #<n> failed; continuing` and the loop
  keeps going over open pull requests; the no-session annotation fires the same way.

The match is the exact reason string the script prints, so the other `stage=none`
reasons never trigger the annotation. The annotation uses GitHub's `::warning::`
workflow command: it shows on the run without failing the job. The label-sync block,
the seven label rows, the fork guard and the `actions/checkout` pin are unchanged.
