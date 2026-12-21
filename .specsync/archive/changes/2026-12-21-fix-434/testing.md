---
change: fix-434
artifact: testing
---

# Testing

- New test in `tests/humans.rs`: `chough checkpoint --help` describes `--no-native` as
  being for a decision that is neither an approval nor a review, names `--verdict block`
  for a request for changes at a review gate, and no longer says "such as a request for
  changes." Red before, green after.
- Case `TC-records-request-for-changes-rule` binds it.
- `fledge lanes run verify`, including the skill-copy checks.
