---
change: coverage-for-the-fix-544-delta-consequence-pin-swaps-in-tests-humans-rs
artifact: design
---

# Design

No new design: the pin swaps landed in 5ffdbb19 (resume worker w-544b). The 4
assertions across 3 tests now pin the passthrough sentence — "native approval driven
by the gate close as <actor> (relayed: human words quoted above, recorded by
<recorder>; a relayed claim, not authenticated)" — and the 3 case files match. This
change exists so the audit's coverage gate sees a covering record.
