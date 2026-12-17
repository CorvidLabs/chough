---
id: fix-migrate-421
state: verifying
type: feature
base_commit: 7ead80cff74cd318dc9343759089c186de41e5af
---

# Fix-migrate-421

## Intent

fix-migrate-421

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- migrate's skill follow-up skips uninspectable symlinked host skill folders and counts only known-outdated or missing files; cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, and cargo test --locked --test migrate --test skill_releases pass

## No-spec Rationale

Bug fix aligning migrate skill follow-up advice with existing uninspected-host and actionable-state behavior; no canonical spec contract changes (#421).
