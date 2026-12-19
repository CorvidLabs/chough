---
change: fix-526
artifact: context
---

# Context

Issue #526 (Jackdaw process audit wave 1): `chough change check <id>`, which runs `specsync change check <id> --commit`, sweeps an unrelated uncommitted file into its `chore(lifecycle): materialize <id>` commit, because SpecSync's lifecycle commit takes every tracked edit in the tree. Reproduced at chough 0.6.7 with SpecSync 6.4.0: a dirtied, undeclared README.md rode into the materialize commit beside the materialized spec and the change's records.

Constraints from the issue's Expected: the check never commits a file outside the change's declared paths and Chough's own records; before SpecSync runs, Chough refuses when the working tree has uncommitted changes outside them, names the files, and gives the command (`git stash push -- <files>` or commit them first); nothing is written or committed on that refusal. Preference: refuse, not warn. Part of "never waste a commit": a command that commits validates first.

The issue's related comment (a committed out-of-scope change still reported verified under `--no-commit`) is a second manifestation the comment itself marks as "could", outside this wave-1 fix direction.