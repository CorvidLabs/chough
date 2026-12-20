---
spec: cli
---

# Delta: cli

## Added

### REQUIREMENT REQ-cli-090

Relayed approval decisions read as passthrough. When a relayed human decision's gate close drives the native step (REQ-cli-071's passthrough), the sentence chough writes into the session's Decisions and why SHALL describe the passthrough — `native approval driven by the gate close as <actor> (relayed: human words quoted above, recorded by <recorder>; a relayed claim, not authenticated)` — and SHALL NOT phrase the write as an agent running an approve command as the human (no `ran specsync change approve ... as <actor>` form). The same wording SHALL be carried by `--json` output. Sessions already recorded keep their existing sentences: records are append-only and are never rewritten.

#### Acceptance Criteria

- Closing a gate whose native step is `specsync change approve` writes the passthrough-phrased sentence with the actor, recorder and the relayed-claim marker, and the words `ran specsync change approve` do not appear in the new sentence.
- The `--json` session output carries the same sentence.
- A session recorded before this change is left byte-identical.
