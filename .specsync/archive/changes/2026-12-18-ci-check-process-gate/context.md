---
change: ci-check-process-gate
artifact: context
---

# Context

CorvidLabs/jackdaw#368 requests a reusable CI process gate in Chough (`chough ci check`) so repositories adopting Chough, SpecSync, and HI can verify on pull requests that code/config changes carry a Chough session, a SpecSync change (when `.specsync/` exists), and at least one cited existing HI criterion ID (when `hi/` or `INTENT.md` exists), while allowing docs-only PRs and explicit CI waivers.
