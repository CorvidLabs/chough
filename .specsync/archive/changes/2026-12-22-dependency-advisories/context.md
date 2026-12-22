---
change: dependency-advisories
artifact: context
---

# Context

`cargo install chough --version 0.9.1 --locked` warned that `serde` 1.0.229 is yanked. `cargo audit` then named four advisories in `Cargo.lock`. Chough 0.9.1 cannot reach the three in `serde_json`: it does not enable `raw_value`, and it has no map with boolean keys. The one in `curve25519-dalek` needs nightly Rust and an AVX-512 CPU.
