---
change: fix-388
artifact: context
---

# Context

The 0.6.2 candidate swarm (s9, fresh eyes, 2026-11-18) ran Chough in a project without
SpecSync and found it built around SpecSync:

- F2: a gate at plan defaulted to `drives approve`; after `--no-native-change` the
  human's `--close-gate` was refused (`refused:no-native-change`), and the only way out,
  `--no-native`, made `next` read the approval as a request for changes. Accept was the
  same.
- F3: cases were unusable: `requirements = []` was refused, and at test `next` kept
  saying `Run: chough cases run` after a passing `evidence add`.
- F11: the identity file required `specsync_actor` even without SpecSync.
- F12: `next` said `Continue plan/build` with no Run line, and a custom
  `--next-action` carried over stage moves.

Leif approved this scope on 2026-12-21 ("yes approve all of them, keep going"), after
#434 merged, since both modify REQ-records-008.
