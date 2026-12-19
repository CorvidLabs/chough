---
change: fix-531
artifact: docs
---

# Docs

`docs/cli.md` (FLOW-18 requires docs to match behaviour):

- the `chough change` command table gains the `chough change audit` row, mapping
  to `specsync change audit` with the attribution block appended;
- a short section describes the attribution: whose finding it is, the `not yours`
  marker, and the wait-or-ask advice, with the issue #531 example;
- the `chough next` description notes the conditional audit read when another
  change is open on the base.

`fledge.toml`'s `audit` task comment, if any, keeps naming the wrapper. No other
doc names the raw `specsync change audit` as the lane step (checked: only
`docs/ci.md` mentions `change audit`, for the CI inspector's own readers, which
is unrelated and stays).