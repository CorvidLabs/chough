---
change: fix-562
artifact: context
---

# Context

#562: on main (0.8.0) a full `cargo test` leaves two `corvid-key/v1` key files in the
repository root. The help-tree sweeps in `tests/output_safety.rs` run every leaf
command through `sweep_run`, which passes `--root <copy>` but sets no working
directory, and `chough attest keygen --key <value>` resolves `--key` against the
process's working directory. Under `cargo test` that is the crate root.

The local verify lane runs `test` before `audit`, and SpecSync's audit then refuses the
probe-named file as a non-portable path, so the lane fails on every branch after a full
test run. It was seen while verifying #219 and #411 and blocks the 1.0 release-prep
lane. Whether `attest` should resolve a relative `--key` against `--root` is a product
question (REQ-cli-091), left out of this change.
