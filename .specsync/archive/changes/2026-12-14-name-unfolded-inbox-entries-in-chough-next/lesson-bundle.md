# Lesson bundle: name-unfolded-inbox-entries-in-chough-next

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Name unfolded inbox entries in chough next
- **Kind**: BugFix
- **Specs**: cli, history
- **Paths**: src/main.rs, src/sessions.rs, tests/next.rs, docs/cli.md, changelog.d/2026-12-14-next-names-unfolded-inbox.md
- **Acceptance**: With unfolded inbox entries, chough next text names the count, the sender, and chough inbox fold, and Open questions stays none until fold. With an empty inbox, next prints no Inbox line.

## Evidence

- Verification commit: `4f0f26d4d79ea601abcf5281fb7164dfaf32e8b1`
- Base commit: `ee8d259579e38257fd14738382061f49a54fa0ca`
- Verified by: `specsync check --spec cli --spec history`

## From the change's context.md

# Context

A second agent can `chough inbox add` a question or a completed note. Until `chough inbox fold`, that note is not an Open thread. `chough next` used to say Open questions: none and never mention the inbox, so the coordinator only found the report by running `chough inbox list`.

This adds an Inbox line when the count is not zero: the count, up to three senders, and `chough inbox fold`. An empty inbox adds no line. The scope gate stays open.

## From the change's design.md

# Design

No visual change. The next text gains one line only when the unfolded count is not zero. The next action and its Run line stay whatever the stage already named. Folding still moves a question into Open threads.

## From the change's testing.md

# Testing

`cargo test --test next` passed 43 tests, including `next_names_unfolded_inbox_entries_before_they_are_folded` and `both_forms_stay_within_the_cap_with_totals_for_large_records`. The new test checks the empty inbox prints no Inbox line, then two entries from agent-2 print the count and `chough inbox fold` while Open questions stays none.

## Where these lessons go

- `specs/cli/cli.3md`
- `specs/history/context.md`
