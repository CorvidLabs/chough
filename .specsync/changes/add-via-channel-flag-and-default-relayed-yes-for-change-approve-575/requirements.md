---
change: add-via-channel-flag-and-default-relayed-yes-for-change-approve-575
artifact: requirements
---

# Requirements

`REQ-cli-071` (#575): `chough change approve` accepts optional `--via <channel>` (writing `relayed=<channel>`, or `relayed=yes` when omitted, and refusing blank `--via` as `refused:incomplete-relay`).
