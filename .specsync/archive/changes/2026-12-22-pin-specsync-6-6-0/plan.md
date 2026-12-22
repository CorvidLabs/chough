---
change: pin-specsync-6-6-0
artifact: plan
---

# Plan

## Approach

Move every 6.4.4 pin to 6.6.0 and its action commit `4bb1ce42f2ca005cd1ee35c71251346489842872`. Create declared folders first in the fixtures, the exercise script and the walkthrough, and state the rule in the skill and `AGENTS.md`.

## Out of scope

- Requirement text and Chough behavior.
- The unregistered 0.6.3 skill references, which predate this change.

## Steps

1. Move the pins, install hints and their test assertions.
2. Fix the fixtures, exercise and walkthrough for the declared-path rule.
3. Register the released skill references this change replaces, and refresh the skill release manifest.

## Risks

- A missed pin leaves CI and docs disagreeing. `tests/package.rs` and `tests/docs.rs` check that they agree.

## Constraints consulted

- FLOW-18: docs, skill and version pins say what works.
