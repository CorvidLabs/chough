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
- [ ] Cases bound: TC-cli-close-gate-idempotent links REQ-cli-050 now (canonical); TC-cli-req-id-registry-collision links REQ-cli-067 until REQ-cli-087 materializes, then re-binds to REQ-cli-087 — cases check resolves native-change-added requirement ids only from native state approved/implementing onward.
- [ ] Changelog fragment.