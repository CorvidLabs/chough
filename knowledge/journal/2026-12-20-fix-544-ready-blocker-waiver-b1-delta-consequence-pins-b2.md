---
id: 2026-12-20-fix-544-ready-blocker-waiver-b1-delta-consequence-pins-b2
title: "fix-544 ready-blocker waiver: B1 delta-consequence pins + B2 materialization fragments (Leif, relayed)"
type: journal
tags: [chough/journal, chough/learned]
date: 2026-12-20
time: 2026-12-20T16:08:30Z
kind: learned
links: [.specsync/changes/fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve]
actor:
  - terminal: t27g
---
# fix-544 ready-blocker waiver: B1 delta-consequence pins + B2 materialization fragments (Leif, relayed)

Leif waived fix-544's ready findings (pi chat 01a289c2, ~08:50 MT, answered to t1x6; relayed via t1x6 hc message; recorded here by GLM-5.3-Flash-oQ4e-mtp t27g — a relayed claim, not authenticated). B1: tests/humans.rs pins the old approval sentence in 4 assertions across 3 tests and 3 case files (records.humans.cases.toml, cli.gates-as-human.cases.toml, cli.fresh-eyes.cases.toml) — delta-consequence of the REQ-cli-090 wording change, same class as fix-1190's step-list pins. B2: materialized specs/cli/requirements.md + specs/cli/history/fix-544 fragment + the missing changelog.d repo-convention fragment (#1174 class) are undeclared affected_paths. Disposition: worker updates the pins and adds the fragment; src/humans.rs Step::summary Approve arm retirement is a FOLLOW-UP change, not fix-544.

Read more: [.specsync/changes/fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve](../../.specsync/changes/fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve)
