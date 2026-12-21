---
change: fix-561
artifact: context
---

# Context

#220 (qualify one local agent setup, LIFE-22) was closed on 2026-12-21: local models
have run Chough in daily production workflows for about a month. The reproducible
setup on record is the 2026-11-18 local team on #265 (Nemotron 3.5 Super orchestrator,
Flint 40B worker, Ripple 65B reviewer, all on Ollama, launched with an hc
`nemotron-orchestrator` template). The repository still marks the local hc template
`unqualified until #220` in the manifest, README, docs, the template's description
and REQ-cli-065, and `tests/integrations.rs` pins that. Leif approved this scope on
2026-12-21 ("yes approve all of them, keep going"), keeping the command placeholder.
