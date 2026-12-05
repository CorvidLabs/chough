---
change: fix-431-agents-md-still-tells-clones-to-run-specsync-merge-install-which-adds-back-the-spec-merge-line-404-removed
artifact: testing
---

# Testing

- tests/package.rs::requirements_merge_through_specsync_s_driver… passes on a
  tree where the docs were followed (cargo test --locked --test package).
- Fresh-clone simulation: after following AGENTS.md's setup in a temp clone,
  git status is clean.
- specsync check — consistent with the committed tree.
