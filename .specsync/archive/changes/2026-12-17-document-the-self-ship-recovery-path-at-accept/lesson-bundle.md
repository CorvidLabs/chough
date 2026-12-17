# Lesson bundle: document-the-self-ship-recovery-path-at-accept

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Document the self-ship recovery path at accept
- **Kind**: Documentation
- **Specs**: cli
- **Paths**: skills/chough-workflow/references/accept.md, .agents/skills/chough-workflow/references/accept.md, src/skill.rs, tests/fixtures/skill-releases/manifest.json, tests/skill_releases.rs, changelog.d/2026-12-17-accept-self-ship-recovery.md
- **Acceptance**: The accept reference (canonical and .agents copy, identical) names the recovery for a repo with no configured human and an open review gate: --close-gate refuses there, so the agent withdraws the gate with --clear-awaiting-human, records its own review only under a recorded standing authority, ships, and moves to done with stage advance --reason; the 0.6.5 accept.md digest is known-outdated so installed copies update, and the skill-release fixture pins the new current bundle.

## Evidence

- Verification commit: `1ee704ce86757449d2524eaec2de3b7089567a86`
- Base commit: `091fe723c20c14911e7a9cb285024a4586b6f174`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

On dogfood repositories with no configured `[[human]]`, a session that already opened
an `--awaiting-human` review gate cannot close it: `chough checkpoint --close-gate` and
`chough change ship --close-gate` resolve `--decided-by` to a configured human and
refuse as `refused:human-identity-unknown`, and `chough change ship` without the relay
refuses as `refused:gate-open`. The self-shipped sessions of PRs #469-#473 recovered by
withdrawing the gate and advancing with a reason; the accept reference did not say so.

## From the change's design.md

# Design

A "Self-ship with no configured human" subsection after the accept reference's
standing-authority paragraph, in both identical copies, naming the refusals and the
four-step recovery. The replaced 0.6.5 digest joins the known-outdated list in
`src/skill.rs`; the skill-release fixture's current bundle digest and its manifest pin
move to the new file, as #451 did.

## Where these lessons go

- `specs/cli/cli.3md`
