---
change: pin-specsync-6-6-0
artifact: testing
---

# Testing

- `cargo nextest run --locked` with SpecSync 6.6.0: 1,223 passed, 0 failed.
- `.github/scripts/test-specsync-archive.py`: 25 passed.
- `examples/feature-bug-loop.sh`: passed.
- `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --check`: clean.
