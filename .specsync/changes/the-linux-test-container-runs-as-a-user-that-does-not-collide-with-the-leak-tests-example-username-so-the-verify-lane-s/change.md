---
id: the-linux-test-container-runs-as-a-user-that-does-not-collide-with-the-leak-tests-example-username-so-the-verify-lane-s
state: verifying
type: bug_fix
base_commit: 5ac11a0e7b3c0b2b6ee3af729be5f04b3c28bb10
---

# The Linux test container runs as a user that does not collide with the leak tests' example username, so the verify lane's leak check no longer flags their own case files

## Intent

The Linux test container runs as a user that does not collide with the leak tests' example username, so the verify lane's leak check no longer flags their own case files

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- fledge run linux-verify passes the leaks step with no user-name finding against the repository's own case files. The container user is choughci (uid 501) across Dockerfile, image.sh and README. cargo test --locked is unaffected. No product or leak-matcher behavior changes.

## No-spec Rationale

Not applicable
