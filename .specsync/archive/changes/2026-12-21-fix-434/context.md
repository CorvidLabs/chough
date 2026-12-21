---
change: fix-434
artifact: context
---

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
