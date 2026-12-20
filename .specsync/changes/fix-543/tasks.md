---
change: fix-543
artifact: tasks
---

# Tasks

- [x] Requirement-ID scanner: parse a change's deltas for new REQ-<family>-NNN; collect claims from other open changes; compute tracked family maximum from specs + history.
- [x] `change ready`: refuse on collision / non-increasing allocation, naming the conflicting change and ID (AC1, AC2, AC3).
- [x] `change new`: run the same check before materializing.
- [x] `checkpoint --close-gate`: idempotent already-closed path, exit 0, `already closed by <actor> at <time>`, no record rewrite (AC4); still-open and mismatched behavior unchanged (AC5).
- [x] Red-first tests covering AC1–AC5.
- [x] Cases bound: TC-cli-close-gate-idempotent links REQ-cli-050 now (canonical); TC-cli-req-id-registry-collision links REQ-cli-067 until REQ-cli-087 materializes, then re-binds to REQ-cli-087 — cases check resolves native-change-added requirement ids only from native state approved/implementing onward.
- [x] Changelog fragment.
