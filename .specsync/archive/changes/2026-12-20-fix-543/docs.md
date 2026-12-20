---
change: fix-543
artifact: docs
---

# Docs

- Update the change-creation section of the workflow docs: `change ready` now
  guards requirement-ID allocation across open changes (show the refusal
  wording).
- Update the gate/orchestration docs: `checkpoint --close-gate` is safe to
  retry in batch loops; an already-closed gate exits 0 with the original
  actor and time.
- Changelog fragment under `changelog.d/` describing both behaviors.