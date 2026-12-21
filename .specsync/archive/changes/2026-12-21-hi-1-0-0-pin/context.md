---
change: hi-1-0-0-pin
artifact: context
---

# Context

hi 1.0.0 (crate `human-intent`) was published on 2026-12-21 and freezes the HI-1
contract. Chough's toolchain pin (D-019, REQ-cli-019) still names hi 0.8.0 in CI,
README, AGENTS.md, docs/ci.md, docs/integrations.md and the SpecSync config header.
The chough 1.0.0 handoff (#231) asks for the pin to move to 1.0.0 before the release.

hi 1.0.0's changes from 0.8.0 are additive: `hi export <ID>`, a seed upgrade of an
untouched 0.8 `hi/AGENTS.md`, and clearer messages for the no-product-why note and two
scope refusals. Exit codes and the ID grammar are unchanged. Chough never parses hi's
messages; it reads `hi/AGENTS.md` only as a file.
