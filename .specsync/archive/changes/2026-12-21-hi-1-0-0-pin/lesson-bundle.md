# Lesson bundle: hi-1-0-0-pin

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Hi 1.0.0 pin
- **Kind**: Operations
- **Paths**: .github/workflows/ci.yml, .specsync/config.toml, AGENTS.md, README.md, docs/ci.md, docs/integrations.md, docs/DECISIONS.md, hi/AGENTS.md, tests/package.rs, changelog.d/2026-12-21-hi-1-0-0-pin.md
- **Acceptance**: Every hi pin (CI installs, README, AGENTS.md, docs/ci.md, docs/integrations.md, the SpecSync config header) names 1.0.0 and tests/package.rs's pin agreement test passes; hi/AGENTS.md is the hi 1.0 seed; fledge lanes run verify passes with hi 1.0.0 on PATH, and hosted CI passes

## Evidence

- Verification commit: `8cbc4f463980bd0633cf71486fb91526d72b63ca`
- Base commit: `d15296996917fd65dab6240910ab29665aeb37f2`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

hi 1.0.0 (crate `human-intent`) was published on 2026-12-21 and freezes the HI-1
contract. Chough's toolchain pin (D-019, REQ-cli-019) still names hi 0.8.0 in CI,
README, AGENTS.md, docs/ci.md, docs/integrations.md and the SpecSync config header.
The chough 1.0.0 handoff (#231) asks for the pin to move to 1.0.0 before the release.

hi 1.0.0's changes from 0.8.0 are additive: `hi export <ID>`, a seed upgrade of an
untouched 0.8 `hi/AGENTS.md`, and clearer messages for the no-product-why note and two
scope refusals. Exit codes and the ID grammar are unchanged. Chough never parses hi's
messages; it reads `hi/AGENTS.md` only as a file.

## From the change's design.md

# Design

No design change: string pins and one seeded template. The Dockerfile already takes
the hi version from the CI pin (REQ-cli-019).

## From the change's testing.md

# Testing

- tests/package.rs's pin agreement test (TC-cli-0110) with 1.0.0 everywhere.
- The full `fledge lanes run verify` with hi 1.0.0 first on PATH (its toolchain step
  checks the installed hi against the CI pin), then hosted CI, which installs 1.0.0.

## Where these lessons go

This change declared no affected specs, so there is no module context to fold into.
