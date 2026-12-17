---
change: fix-approval-handoffs
artifact: context
---

# Context

Three autoresearch fixes address relayed-approval and native handoff friction in `chough`:
- `#476`: Native `specsync` documents handed off raw `specsync change answer`/`approve` commands without a `chough change` stderr annotation.
- `#475`: `chough change approve` did not resolve `--actor` through the configured human identity table the way relayed gate closes do.
- `#487`: Closing a gate that drives approval ran a duplicate native approve even when the approval ledger already recorded that same decision.

Review also identified two follow-ups: structured field-boundary matching in `decision_already_approved` so shorter substrings do not falsely match, and avoiding duplicate `Next:` lines on `chough change new`/`answer`.
