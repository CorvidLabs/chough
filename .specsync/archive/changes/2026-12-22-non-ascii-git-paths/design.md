---
change: non-ascii-git-paths
artifact: design
---

# Design

- The four Git calls ask for `-z`, as Chough's other path lists already do. Git then prints each name as it is on disk, with a NUL between names.
- With `-z`, `git diff --numstat` gives a renamed file as two names. The summary shows `old => new`, with both paths in full. Before, Git shortened it, as in `src/{old => new}`.
- `git status` also gets `--no-renames`, so each entry holds one path.
