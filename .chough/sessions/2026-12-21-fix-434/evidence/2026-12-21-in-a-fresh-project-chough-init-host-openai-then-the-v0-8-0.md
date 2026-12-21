---
kind: evidence
id: 2026-12-21-in-a-fresh-project-chough-init-host-openai-then-the-v0-8-0
aliases: []
claim: "In a fresh project, chough init --host openai, then the v0.8.0 references/lifecycle.md (origin/main 0af4a355) written over the installed copy: chough skill status reports it known-outdated (before the KNOWN_PREVIOUS entry it reported edited, so skill update would have kept it), and chough skill update --host openai makes it current."
result: passed
evidence_kind: product-test
method: manual
track: functional
revision: 0af4a3558677be97c447b514f617cdf0820b3564
content: 96318ac937dd530b827e264ea004df1e967ff65c67f94113aa89e3a36abf66d4
environment: local-macos-arm64
criteria: [FLOW-23]
requirements: []
contracts: []
limitations:
  - Run once by hand on macOS arm64; the release corpus in tests/skill_releases.rs does not pin v0.8.0, so no automated test covers this path.
observed: 2026-12-21T20:39:44Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**In a fresh project, chough init --host openai, then the v0.8.0 references/lifecycle.md (origin/main 0af4a355) written over the installed copy: chough skill status reports it known-outdated (before the KNOWN_PREVIOUS entry it reported edited, so skill update would have kept it), and chough skill update --host openai makes it current.**

Recorded as passed in local-macos-arm64 at revision 0af4a3558677, observed 2026-12-21T20:39:44Z.
