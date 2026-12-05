# Lesson bundle: delta-requirement-id-resolution-accepts-specsync-s-canonical-heading-case-chough-s-added-and-modified-parses-only-added

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Delta requirement-ID resolution accepts SpecSync's canonical heading case: chough's added_and_modified parses only ## ADDED/## MODIFIED while specsync's documented semantic delta format is ## Added/## Modified (docs/HLD.md:882), so a canonical delta's added requirement fails requirement-link validation in cases and evidence (seen live in tob REQ-core-50: 'its core delta does not add or modify REQ-core-50')
- **Kind**: BugFix
- **Specs**: cli
- **Paths**: src/stage.rs, tests/delta_requirements.rs
- **Acceptance**: a canonical ## Added delta resolves case/evidence requirement links; legacy ## ADDED still resolves; cargo test green; the tob REQ-core-50 scenario validates

## Evidence

- Verification commit: `c1fd3c27bbbf94aef570b232f48222805360c1ad`
- Base commit: `1eafa7889fe2a8f3b86ebb4cbe50ccb0e7686b16`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

Live failure 2026-12-04: tob's REQ-core-50 delta (canonical ## Added) refused
requirement links with "its core delta does not add or modify REQ-core-50" —
chough parsed only ## ADDED. Leif: "omg.. we need to fix this!! chough needs
to work and use the entire chough stage cycles".

## From the change's design.md

# Design

src/stage.rs `added_and_modified`: match the section heading
case-insensitively on the operation word (Ascii case-insensitive eq_ignore_ascii_case
against "added"/"modified"), keeping the rest of the logic. Update the unit
test at src/stage.rs:3073 to cover both spellings.

## From the change's testing.md

# Testing

- cargo test (unit tests for both heading spellings).
- Live validation: tob's REQ-core-50 case resolves after the fix.

## Requirement evidence

| Requirement | Evidence |
|-------------|----------|
| REQ-cli-073 | cargo test --bin chough 134/0 incl. added_and_modified_accepts_canonical_heading_case (canonical, legacy, and removed-section spellings); installed binary validated live in tob:  and  both resolve where they previously refused. |

## Where these lessons go

- `specs/cli/cli.3md`
