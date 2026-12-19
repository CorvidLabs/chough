---
change: fix-524-labeler-no-session
artifact: tasks
---

# Tasks

1. Change the final `else` branch of `tools/chough-label-prs.sh` to set the reason
   `no Chough session in this PR` and print it with the `stage=none` line; copy the
   file byte-identically to `integrations/github/chough-label-prs.sh`.
2. Change `.github/workflows/chough-labels.yml` so both invocation sites capture the
   script output and echo the `::warning::` annotation when it contains
   `stage=none (no Chough session in this PR)`; copy it byte-identically to
   `integrations/github/chough-labels.yml`.
3. Add the changelog fragment
   `changelog.d/2026-12-19-fix-524-labeler-no-session.md`.
4. At the test stage, add `.chough/cases/cli.labeler-no-session.cases.toml` binding
   REQ-cli-083 and record evidence for the checks in testing.md.

Human gates and post-verification steps, as plain text per the repo's tasks lesson:

- Scope approval: the awaiting-human gate on this session, decided by Leif at the
  gate; the agent records the decision only from his words.
- Implementation review at accept, before native archival (FLOW-10).
- Push, pull request and CI results are the human's steps after the branch is
  ready; the agent does not push or open a pull request.
