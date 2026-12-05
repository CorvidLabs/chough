# Lesson bundle: fix-431-agents-md-still-tells-clones-to-run-specsync-merge-install-which-adds-back-the-spec-merge-line-404-removed

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix-431-agents-md-still-tells-clones-to-run-specsync-merge-install-which-adds-back-the-spec-merge-line-404-removed
- **Kind**: BugFix
- **Paths**: AGENTS.md, .gitattributes, docs/cli.md
- **Acceptance**: AGENTS.md's clone-setup section gives the two git config merge.driver commands and no longer mentions 'specsync merge --install'; the .gitattributes comment and docs/cli.md agree (requirements.md keeps the merge driver; *.spec.md needs none, history fragments record changes); the tree's .gitattributes is unchanged by following the docs (a fresh clone stays clean); specsync check passes.

## Evidence

- Verification commit: `487378e199f9063000ec12253701e64d6e6edfeb`
- Base commit: `aba8f1424d6bbd7ab37b2b0a971c38f8d4790dd4`
- Verified by: `specsync check (no spec in scope)`

## From the change's context.md

# Context

Triage 2026-12-05 (r-choughtriage, Finding 2): AGENTS.md:55 still says "run
'specsync merge --install' once, so specs/**/requirements.md merges through
SpecSync's driver" — but SpecSync 6.4.0's --install ALSO writes
'specs/**/*.spec.md merge=specsync', the line #404 deliberately removed
(.gitattributes:24 holds only the requirements.md driver). An agent following
AGENTS.md in a fresh clone dirties .gitattributes and fails
tests/package.rs::requirements_merge_through_specsync_s_driver… The same
instruction sits in the .gitattributes comment (:19-21) and docs/cli.md:814.
Leif approved the hygiene batch 2026-12-05 ("all of it now fan out"; closes
confirmed via his selections).

## From the change's design.md

# Design

Docs-only: replace the --install sentence in AGENTS.md with the two explicit
'git config --local merge.specsync-requirements.driver …' commands (matching
how AGENTS.md documents chough's own drivers), and align the .gitattributes
comment and docs/cli.md to name the same driver without --install. No
.gitattributes attribute lines change; no requirement text moves.

## From the change's testing.md

# Testing

- tests/package.rs::requirements_merge_through_specsync_s_driver… passes on a
  tree where the docs were followed (cargo test --locked --test package).
- Fresh-clone simulation: after following AGENTS.md's setup in a temp clone,
  git status is clean.
- specsync check — consistent with the committed tree.

## Where these lessons go

This change declared no affected specs, so there is no module context to fold into.
