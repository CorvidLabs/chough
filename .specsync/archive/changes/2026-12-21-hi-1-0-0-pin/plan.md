---
change: hi-1-0-0-pin
artifact: plan
---

# Plan

## Approach

Move every current hi pin from 0.8.0 to 1.0.0 in one change, so the pin agreement check
(tests/package.rs, REQ-cli-019) stays green, and apply hi 1.0's seed to `hi/AGENTS.md`.

## Out of scope

- Records of past runs that name hi 0.8.0 (bugs, exercises, specs/cli/testing.md,
  docs/first-change.md, the cli.cases.toml expectation about specsync 6.1.2): they
  describe what was observed then.
- The three `hi/` family files whose Intent is still the template comment, which hi
  1.0.0 now names in a note: an existing content gap, not caused by the pin.
- README's "This table documents 0.8.0" (the Chough version; release-prep moves it).

## Steps

1. CI installs, README, AGENTS.md, docs/ci.md, docs/integrations.md, the config header.
2. tests/package.rs pin strings.
3. `hi seed`; a D-023 decision row; a changelog fragment.
4. `fledge lanes run verify` with hi 1.0.0 on PATH; hosted CI.

## Risks

A hi behavior change Chough depends on would show in the lane; none is expected.

## Constraints consulted

D-019, D-021 (pins move together, in agreement), LIFE-21.
