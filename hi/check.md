---
hi: 1
families: [CHECK]
---

# Check

## Intent

<!-- What is this for, and what should it feel like? Write it as a person. -->

## Criteria

- **CHECK-1**  a fresh chough init's own bootstrap files (.agents, .chough, .specsync baseline, hi/, INTENT.md, knowledge/, .gitattributes) are exempt from the affected-paths outside-declared-paths check in chough change ready, because they are chough's own writes, not the change's product surface
- **CHECK-2**  the chough change ready fix line for outside paths is stable across retries: it does not grow by re-suggesting paths it already suggested on the previous run
- **CHECK-3**  stage advance test->accept refuses when the session holds no verification evidence covering the change's requirements: the gate chough's own next output advertises is the gate the advance enforces
