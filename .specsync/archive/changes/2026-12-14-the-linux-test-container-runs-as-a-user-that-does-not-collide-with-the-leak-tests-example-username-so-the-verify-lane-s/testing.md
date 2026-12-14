---
change: the-linux-test-container-runs-as-a-user-that-does-not-collide-with-the-leak-tests-example-username-so-the-verify-lane-s
artifact: testing
---

# Testing

- Rebuild and run the lane: `fledge run linux-image` then `fledge run linux-verify`. The `leaks`
  step must pass with no `user-name` finding against the repository's own case files; before the
  fix it failed at step 9 on the `dev` example username at
  `.chough/cases/records.control-and-echo.cases.toml:134`.
- Confirm the rename is complete: no `dev` user reference remains in `tools/linux/` (the build
  stage name, `USER`, `useradd`, `chown`, and `image.sh`'s `--target`).
- `cargo test --locked` must still pass; `tests/linux_image.rs` pins the image tags
  (`chough-linux:1/2/3`) but not the username, so it is unaffected.
- The product leak matcher (`src/leaks.rs`) and its tests are unchanged; this is a
  test-environment fix only, so no product behaviour test changes.