---
change: fix-539-archive-keeps-session-evidence-and-archives-itself-atomically
artifact: context
---

# Context

Source issue: chough #539 (C1 evidence loss verified: 20 files vanished; C2.1 auto-commit captured 24 deletions; C2.3 routing listed deletion after the fact). Key files to read first: src/doctor.rs, src/session.rs, src/next.rs. This change touches the approval-adjacent record machinery but NOT the relay wording (that is fix-544, separately scoped). #539 was also the reason the orchestrator held a doctor --fix Run-line all through wave-2 batch 1.
