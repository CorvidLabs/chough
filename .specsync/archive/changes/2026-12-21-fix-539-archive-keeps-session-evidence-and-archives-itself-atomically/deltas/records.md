---
spec: records
---

# Delta: records

## Added

### REQUIREMENT REQ-records-017

A pending archive move is session state. A session whose archive move is pending (self-recording marker present, per REQ-history-017) SHALL report that pending move as its next action — naming the marker or the moved paths and the review action — until the move is completed or explicitly reviewed, so `chough next` and every session summary route the operator to review before any deletion.

#### Acceptance Criteria

- A session with a pending archive move reports the review action, with the paths named, as its next action.
- The pending state clears only when the move completes or a human reviews it.
