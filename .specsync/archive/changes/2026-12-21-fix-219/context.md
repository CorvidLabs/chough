---
change: fix-219
artifact: context
---

# Context

Issue #219 is LIFE-24 (Leif, 2026-11-10 MVP interview): Chough ships an optional
`integrations/` folder with versioned example hc templates and a multi-agent
coordination guide (coordinator, merge rule, standalone review and merge commands),
with no runtime dependency on hc, Herdr or Rune.

The templates, manifest and README shipped in PR #253 (change
`219-life-24-integrations-ships-versioned-example-hc-templates-...`, archived
2026-11-14). Its plan named the coordination guide, `integrations/coordination.md`,
as the next PR. It is the last open deliverable of the Chough 1.0 milestone. The
host-matrix harness (#218) is closed.

The guide gathers rules that already exist in `AGENTS.md` and the workflow skill's
`checkpoint.md` and `lifecycle.md` (one session per pull request, `chough inbox add`
for reports, no worktree-rewriting Git command while another agent works there
(#387), archive before merge, the three merge drivers). It adds no Chough behavior.
