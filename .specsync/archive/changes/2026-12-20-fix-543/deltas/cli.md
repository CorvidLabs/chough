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

### REQUIREMENT REQ-cli-050

Relayed decision at a human gate. `chough checkpoint --close-gate <gate>` SHALL close the one open awaiting-human gate whose text is exactly `<gate>`, and SHALL require `--decided-by`, `--words`, `--where` and `--recorded-by`: who is said to have decided, their words verbatim, where and when they said it including any relay, and the agent recording it. When the gate drives a native step it SHALL first run that step as the decided human (REQ-records-008), unless `--no-native` records a decision that is neither an approval nor a review; `--verdict pass|block` SHALL be given to close a gate that drives review without `--no-native`. It SHALL keep every other open gate open, append one `gate-closed` timeline entry for that gate carrying the four values (REQ-history-010), and add one decision to the session's Decisions and why `<decided_by> decided "<gate>": "<words>" (<where>); recorded by <recorded_by>; a relayed claim, not authenticated`. Its output SHALL carry the gate, the four values and the sentence `a relayed claim, not authenticated: it records who is said to have decided, not proof that they did`. Each refusal SHALL save nothing and write no transition: `refused:relay-incomplete` when any of the four is missing or blank, naming the missing flags and the complete command; `refused:relay-without-gate` when any of the four is given without `--close-gate`; `refused:gate-not-open` when no open gate has that exact text and no already-closed gate has it either, naming `chough next`, which lists the open gates; `refused:relay-too-long` when the decision would exceed 4096 bytes, saying to shorten `--words` or `--where`. When an already-closed gate has the exact text, the command SHALL be idempotent per REQ-cli-088: exit 0 with `already closed by <actor> at <time>`, saving nothing and writing no transition. `--close-gate` SHALL NOT be combined with `--clear-awaiting-human` or `--awaiting-human`. A relayed decision SHALL write a SpecSync record only through the native step of REQ-records-008, for a gate that drives one, and SHALL NOT itself satisfy or bypass any stage gate: reaching build, test, accept and done keeps reading native state. Every value SHALL pass REQ-records-006 before anything runs. `--clear-awaiting-human` SHALL keep withdrawing every open gate with no relay and no decision. Chough SHALL NOT authenticate any of the four values. Trace: FLOW-16, FLOW-10, FLOW-13, FLOW-3, FLOW-23.

#### Acceptance Criteria

- With gates A and B open, `--close-gate A` with the four values closes only A:
  - B stays open, and advance is still refused with `refused:awaiting-human` naming B;
  - one `gate-closed` timeline entry for A carries the four values byte for byte;
  - the decision appears in `chough next` from a fresh process, and the output carries the boundary sentence.
- A missing or blank value, a value without `--close-gate`, a gate that is not open and an over-long decision each refuse with the checkpoint and history unchanged, and the command each refusal names then succeeds.
- Repeating `--close-gate` on an already-closed gate whose text matches exits 0 with `already closed by <actor> at <time>`, and the checkpoint and history are unchanged (REQ-cli-088).
- With a native change in draft, closing a gate that drives nothing leaves every SpecSync file byte-identical and advance to build is still refused by the native gate; closing its scope gate, which drives approval, runs the approval as the configured human, and the advance then reads native state as usual.
- `--clear-awaiting-human` still closes every open gate and writes no relay, no decision and no SpecSync record.