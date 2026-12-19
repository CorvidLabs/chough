---
change: fix-543
artifact: tasks
---

# Tasks

- [ ] Requirement-ID scanner: parse a change's deltas for new REQ-<family>-NNN; collect claims from other open changes; compute tracked family maximum from specs + history.
- [ ] `change ready`: refuse on collision / non-increasing allocation, naming the conflicting change and ID (AC1, AC2, AC3).
- [ ] `change new`: run the same check before materializing.
- [ ] `checkpoint --close-gate`: idempotent already-closed path, exit 0, `already closed by <actor> at <time>`, no record rewrite (AC4); still-open and mismatched behavior unchanged (AC5).
- [ ] Red-first tests covering AC1–AC5.
- [ ] Cases bound to REQ-cli-087/REQ-cli-088.
- [ ] Changelog fragment.