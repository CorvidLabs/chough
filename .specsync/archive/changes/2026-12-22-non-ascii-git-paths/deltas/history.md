## ADDED

### REQUIREMENT REQ-history-019

A pending move of any file name. A pending archive move SHALL count as complete once Git holds every moved path at HEAD, whatever characters a moved file's name holds. Trace: DRIVE-18.

Acceptance Criteria
- A pending move that includes a note named `señal.md` is no longer pending after the move is committed.
