---
change: dependency-advisories
artifact: design
---

# Design

- Update only `serde`, `serde_core`, `serde_derive` and `serde_json`. Rust 1.88 still builds them.
- `release-check` ends with `cargo audit --deny yanked`, because it already runs before every release. CI does not run it, so a new advisory does not fail an unrelated pull request.
- `.cargo/audit.toml` accepts RUSTSEC-2026-0620 with its reason. Its fix needs `ed25519-dalek` 3, which is a separate change.
