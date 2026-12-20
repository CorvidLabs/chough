---
change: fix-529
artifact: requirements
---

# Requirements

One canonical requirement changes, through the approved delta at
`.specsync/changes/fix-529/deltas/cli.md`, materialized by SpecSync at `check`
time — never hand-edited:

- `REQ-cli-057` (SpecSync change steps through Chough): `chough change new`
  records the change it created as the active session's native change when its
  reply reports a valid change ID, folding in `chough checkpoint --native-change
  <id>` (the recorded `no_native_change` reason is removed), so an approve-driving
  scope gate never refuses `refused:no-native-change` after the human answered.
  The `.chough/` write exception, the warn-don't-rebind rule for a session that
  already records another change, and the unchanged old-input behavior are added
  to the requirement and its acceptance criteria (#529).

No other requirement changes. REQ-cli-076 (Chough's own output teaches the
lifecycle) is satisfied as written: the Next: line still names the chough-native
next steps and the human-decision wrapper. The HI criterion CLI-2's parenthetical
lists the old manual-record step; amending that human wording is a separate HI
act, flagged in the run report, not part of this change.
