---
spec: cli
---

# Delta: cli

## Added

### REQUIREMENT REQ-cli-087

Cross-change requirement-ID registry. `chough change ready` SHALL compare each
new `REQ-<family>-NNN` allocation proposed by the change's own `deltas/*.md`
against (a) the allocations claimed by every other open change under
`.specsync/changes/*/deltas/` and (b) the tracked maximum for that family (the
highest `REQ-<family>-NNN` in canonical specs and git-tracked history
fragments). On a collision or a non-increasing allocation it SHALL exit
non-zero and name the conflicting change and the colliding ID, so the author
renumbers before approval rather than after. Changes that propose no new
requirement IDs SHALL pass untouched.

#### Acceptance Criteria

- With a second open change claiming the same new REQ id, `chough change ready` exits non-zero and names the conflicting change and the colliding id.
- A proposed id at or below the tracked family maximum is refused with the maximum named.
- A delta whose new ids are unique among open changes and above the tracked maximum passes ready unchanged.

### REQUIREMENT REQ-cli-088

Idempotent batch gate-closing. `chough checkpoint --close-gate` against a gate
that is already closed
exits 0 and prints an explicit `already closed by <actor> at <time>` message
instead of an error or a silent skip, so an orchestrator loop can safely retry
batch gate-closes across checkouts without distinguishing success from a silent
skip. It SHALL NOT rewrite the existing decision record, append a new event, or
name an actor that did not make the decision.

#### Acceptance Criteria

- The repeated close exits 0 and prints `already closed by <actor> at <time>`.
- The existing decision record is not modified and no new event is appended.
- A still-open gate closes as today; a mismatched gate ID still errors.

## Modified

None.

## Removed

None.