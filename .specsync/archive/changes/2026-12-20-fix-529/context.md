---
change: fix-529
artifact: context
---

# Context

`chough change new` runs `specsync change new` and passes its output through, but
does not record the created change as the session's native change. An agent that
follows the printed hint opens the scope gate with
`chough checkpoint --awaiting-human "Approve the scope of <id>" --drives approve`,
which succeeds; only when the human's decision is relayed does `--close-gate`
refuse `refused:no-native-change`, after the human already answered — the worst
moment (chough#529, Kyntrin's process audit, reproduced on chough 0.6.7 at main
9f16614).

Constraints this run works under:

- REQ-cli-057's passthrough is preserved: SpecSync's stdout, stderr and exit code
  pass through unchanged; the recording is an add-on step that never changes them.
- Old inputs keep working: a SpecSync reply without a change id, or no open
  session, leaves `chough change new`'s behaviour exactly as before.
- A session that already records a different native change is never silently
  rebound; the command warns on stderr and leaves the session as it was.
- The folded-in recording does not repeat `chough checkpoint --native-change`'s
  `ensure_native_change_known` status read: the id comes from SpecSync's own
  creation reply, the most authoritative source there is.
- The requirement text this change alters (REQ-cli-057) is materialized by
  SpecSync at `check` time after approval, never hand-edited (Starling #55).
