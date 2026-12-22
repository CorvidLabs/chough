---
change: release-prep-for-chough-0-9-1
artifact: testing
---

# Testing

`cargo test --locked --test changelog --test package --test docs`: 19, 38 and 23 tests pass. `cargo package --list --locked` lists only the expected files. `fledge run release-check` runs on the committed branch.
