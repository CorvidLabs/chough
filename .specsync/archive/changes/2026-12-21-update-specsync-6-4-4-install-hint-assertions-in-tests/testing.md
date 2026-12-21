---
change: update-specsync-6-4-4-install-hint-assertions-in-tests
artifact: testing
---

# Testing

## Verification plan

- `cargo test --offline --test change --test ready --test package --test docs --test skill_releases` (172/172 passed).
- `specsync check --spec cli`.

## Acceptance checks

- `tests/change.rs` (`a_missing_specsync_refuses_naming_install_and_the_step_to_rerun`) passes.
- `tests/ready.rs` (`a_missing_specsync_names_the_install_command`, `a_specsync_without_the_dry_run_names_the_install_command`) passes.
