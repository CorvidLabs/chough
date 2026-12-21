# Lesson bundle: fix-219

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 219
- **Kind**: Documentation
- **Specs**: cli
- **Paths**: integrations/coordination.md, integrations/README.md, docs/integrations.md, tests/integrations.rs, changelog.d/2026-12-21-fix-219.md, .chough/cases/cli.coordination-guide.cases.toml
- **Acceptance**: integrations/coordination.md exists and covers the coordinator role, the one worktree, branch and session per agent rule, the merge rule, chough inbox add reporting, and standalone review and merge commands that run without hc; it names each of the five hc templates and says Chough has no runtime dependency on hc, Herdr or Rune; integrations/README.md and docs/integrations.md link it; tests/integrations.rs fails without the guide or without any of those topics (red then green)

## Evidence

- Verification commit: `0fbe0d5a615a7f6ae68f04a916ad5057d2ee941b`
- Base commit: `6136703abc1de18202a2ad0bac96492b815bb0b6`
- Verified by: `specsync check --spec cli`

## From the change's context.md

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

## From the change's design.md

# Design

One Markdown file, `integrations/coordination.md`, with these sections:

1. What it is: optional, no runtime dependency on hc, Herdr or Rune; Rune is a
   separate Fledge plugin.
2. Roles: one coordinator, which talks to the human, assigns work, relays gate
   decisions with their exact words and merges or asks for merges; workers, one per
   task.
3. One agent, one worktree, one branch, one session, one native change, one pull
   request, with the commands to set that up and pin the session.
4. Starting workers: the five versioned hc templates and `hc run`, or any terminal.
5. Reporting back: `chough inbox add` and `inbox fold`; inbox entries never decide.
6. Human gates: `chough gate list` / `gate record`, `checkpoint --close-gate`.
7. Standalone review commands: `chough change ready`, `status`, `check`, `next`,
   `gate list`, `change ship`, all plain CLI with no runner.
8. The merge rule and standalone merge commands: archive first, green required CI at
   the real tip, one pull request at a time, refresh the others afterward in their own
   worktree; the three Git merge drivers.

`integrations/README.md` gets a section linking it; `docs/integrations.md` links it
beside the hc templates. `tests/integrations.rs` gets one test that the guide exists,
says it is optional with no runtime dependency, names every template, and covers
each required topic by a stable phrase or command; the README test also checks the
link. REQ-cli-065 is modified to require the guide.

Rejected: putting the guide in the skill (the skill must not depend on hc, and
coordination is optional); a new requirement ID (the guide is part of the same
integrations folder REQ-cli-065 already covers).

## Where these lessons go

- `specs/cli/cli.3md`
