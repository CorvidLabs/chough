---
id: add-via-channel-flag-and-default-relayed-yes-for-change-approve-575
state: verifying
type: bug_fix
base_commit: 6b0ac19183ba237da1cb424a0a60a554d23094d0
---

# Add --via channel flag and default relayed=yes for change approve (#575)

## Intent

Add --via channel flag and default relayed=yes for change approve (#575)

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- change approve writes relayed=yes by default, relayed=<channel> with --via, and refuses blank --via as refused:incomplete-relay

## No-spec Rationale

REQ-cli-071 and docs/cli.md updated directly in branch for #575
