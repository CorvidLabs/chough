---
change: fix-397
artifact: design
---

# Design

In `src/evidence.rs`, add `requirement_module(root, id)`: take `<module>` from `REQ-<module>-<n>`; when `specs/<module>/` is a folder, use it; otherwise list the folders directly under `specs/` and use the one folder whose name, with each `_` read as `-`, equals `<module>`. None or more than one keeps the ID's own spelling, so the refusal is unchanged. `validate_evidence_links` (no `--contract`) and `owning_module` use it, so the companion searched, the delta consulted (`deltas/<folder>.md`) and the module named in a refusal are the real folder.
