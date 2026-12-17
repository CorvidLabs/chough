---
change: fix-migrate-421
artifact: context
---

# Context

Issue #421 reports that `chough migrate`'s skill follow-up (`skill::update_advice`) fails when a host skill directory is an uninspectable symlink (for example `.codex/skills` symlinked to `../.agents/skills`), refusing the migration plan over a path that prints absolutely. In addition, `update_advice` counted any file state other than `"current"`, even though `chough skill update` only acts on `"known-outdated"` and `"missing"` files (keeping `"edited"` and skipping uninspectable paths).

This change cherry-picks the GLM-reviewed fix (`d0c1dc90`) onto `main` (`7ead80cf`) with a changelog fragment and verification.
