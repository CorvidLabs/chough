---
change: dependency-advisories
artifact: testing
---

# Testing

- `cargo audit --deny yanked` fails on the 0.9.1 lock file, passes after the update, and fails without the exception.
- `tests/package.rs` checks that the release task runs it.
- The full test suite runs with the updated packages.
