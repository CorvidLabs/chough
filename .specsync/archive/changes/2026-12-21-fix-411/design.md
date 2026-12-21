---
change: fix-411
artifact: design
---

# Design

`changes_both_ways(git, commit, id)` in `src/change.rs` today returns every change
other than `id` that `commit` holds both open and archived. It becomes
`holds_both_ways(git, commit, id) -> Option<bool>`: whether `commit` holds `id` itself
both open and archived, by the two `state.json` files, as SpecSync counts them (#333).
`refuse_corrupt_history` keeps everything else: the whole base..HEAD range, the cached
per-tree reads, the shallow-clone, unreadable-commit and unreadable-tree refusals, the
squash-merged base note, and the refusal's wording, which now always names `id`.

Rejected: removing the check (SpecSync still reads the shipping change's own both-ways
history as corrupt, and only after archiving); keeping a list of other changes as a
warning (they no longer affect this ship, so it would be noise).
