---
change: bound-the-relayed-approvals-doctor-finding
artifact: testing
---

# Testing

- New integration test `doctor_bounds_the_relayed_approvals_list` in `tests/doctor.rs`.
- Existing `doctor_surfaces_a_relayed_gate_approval_as_an_advisory_finding` still passes (two approvals, both listed, no `omitted`).
- Case `TC-cli-doctor-relayed-bound` bound to REQ-cli-075 and FLOW-16.
- Full `tests/doctor.rs`, clippy and fmt.
