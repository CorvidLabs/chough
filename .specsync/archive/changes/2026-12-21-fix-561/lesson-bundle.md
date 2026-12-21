# Lesson bundle: fix-561

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 561
- **Kind**: Documentation
- **Specs**: cli
- **Paths**: integrations/templates.toml, integrations/README.md, integrations/local/hc-template.md, docs/integrations.md, tests/integrations.rs, changelog.d/2026-12-21-fix-561.md, .chough/cases/cli.local-template-supported.cases.toml
- **Acceptance**: integrations/templates.toml lists the local template as supported with a new version for its changed description; the integrations README, docs/integrations.md and the template no longer say unqualified until #220; tests/integrations.rs requires every template to be supported (red then green)

## Evidence

- Verification commit: `3bfb089f0bed5c200fe4d46f32f95a2cf9aa0500`
- Base commit: `742250018d1737e02c7f746aed4e95dc56e93b69`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

#220 (qualify one local agent setup, LIFE-22) was closed on 2026-12-21: local models
have run Chough in daily production workflows for about a month. The reproducible
setup on record is the 2026-11-18 local team on #265 (Nemotron 3.5 Super orchestrator,
Flint 40B worker, Ripple 65B reviewer, all on Ollama, launched with an hc
`nemotron-orchestrator` template). The repository still marks the local hc template
`unqualified until #220` in the manifest, README, docs, the template's description
and REQ-cli-065, and `tests/integrations.rs` pins that. Leif approved this scope on
2026-12-21 ("yes approve all of them, keep going"), keeping the command placeholder.

## From the change's design.md

# Design

- REQ-cli-065 (delta): every template's status is `supported`, the local one included;
  the local command stays a placeholder for the person's own local agent.
- `integrations/local/hc-template.md`: the description drops "(unqualified until
  #220)"; version 4 is appended to `templates.toml` with the new digest, and the entry's
  status becomes `supported`.
- `integrations/README.md` and `docs/integrations.md`: the status reads supported, citing
  #220; the placeholder note stays.
- `tests/integrations.rs`: every template must be `supported`.

Rejected: replacing the placeholder command with the Nemotron team's launcher, because
that is a team template, not one agent's command, and setups differ per machine.

## Where these lessons go

- `specs/cli/cli.3md`
