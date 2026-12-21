# Lesson bundle: fix-434

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 434
- **Kind**: BugFix
- **Specs**: records, cli
- **Paths**: src/checkpoint.rs, skills/chough-workflow/references/lifecycle.md, .agents/skills/chough-workflow/references/lifecycle.md, tests/humans.rs, changelog.d/2026-12-21-fix-434.md, .chough/cases/records.request-for-changes-rule.cases.toml, src/skill.rs, tests/fixtures/skill-releases/manifest.json, tests/skill_releases.rs
- **Acceptance**: chough checkpoint --help says --no-native is for a decision that is neither an approval nor a review and names --verdict block for a request for changes at a review gate; REQ-records-008 says the same; the skill's accept closeout no longer offers --no-native for a block at review (red then green in tests/humans.rs)

## Evidence

- Verification commit: `f8651e754a469ef73968a6798cd214532d2ebcc8`
- Base commit: `0af4a3558677be97c447b514f617cdf0820b3564`
- Verified by: `specsync check --spec cli --spec records`

## From the change's context.md

# Context

#434 (0.6.2 documentation audit): the specs disagree on how to record a human's
request for changes at a review gate. REQ-records-008 and the `--no-native` help
(`src/checkpoint.rs`) say a request for changes is "neither an approval nor a review"
and is recorded with `--no-native`. REQ-cli-021, `docs/lifecycle.md` and `chough next`
at accept record it with `--close-gate … --verdict block`, which records SpecSync's
review with verdict block. The skill's accept closeout offers both.

Leif approved the rule proposed on #434 on 2026-12-21 ("yes approve all of them, keep
going"): at a review gate a request for changes is `--verdict block`; `--no-native` is
for a decision that is neither an approval nor a review, such as "change this first"
at a scope gate. 1.0 freezes the records, so the contradiction is fixed before it.

## From the change's design.md

# Design

- REQ-records-008 (delta): a request for changes at a review gate is `--verdict
  block`, and `--no-native` covers decisions that are neither, with a scope gate's
  "change this first" as the example. REQ-cli-021 already says this and is unchanged.
- `src/checkpoint.rs`: the `--no-native` doc comment, which is its `--help` text, says
  the same and names `--verdict block` for a review gate.
- The skill's `references/lifecycle.md`, and its installed copy in `.agents/skills`,
  stop offering `--no-native` for a block at review.
- Behavior is unchanged: both flags already work as REQ-cli-021 describes.

Rejected: making `--no-native` the rule for a review gate, because it would leave
SpecSync without a review record of the human's block, and REQ-cli-021, the docs and
`chough next` all record it with `--verdict block`.

## From the change's testing.md

# Testing

- New test in `tests/humans.rs`: `chough checkpoint --help` describes `--no-native` as
  being for a decision that is neither an approval nor a review, names `--verdict block`
  for a request for changes at a review gate, and no longer says "such as a request for
  changes." Red before, green after.
- Case `TC-records-request-for-changes-rule` binds it.
- `fledge lanes run verify`, including the skill-copy checks.

## Where these lessons go

- `specs/records/context.md`
- `specs/cli/cli.3md`
