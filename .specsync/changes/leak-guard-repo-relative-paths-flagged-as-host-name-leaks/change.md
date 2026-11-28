---
id: leak-guard-repo-relative-paths-flagged-as-host-name-leaks
state: implementing
type: bug_fix
base_commit: 050e2c35b5f4f1f7c16d45e66ca697597803fb80
---

# Leak guard: repo-relative paths flagged as host-name leaks

## Intent

leak guard: repo-relative paths flagged as host-name leaks

## Affected Canonical Specs

- `records`

## Acceptance Criteria

- For a machine whose host name equals the project's own name: a repo-relative source path in a record value (e.g. a source file path inside the project's source tree, in state.json affected_paths or a case definition) produces NO host-name finding and redacts nothing; an absolute machine path that contains the host name (e.g. a home-directory path) still produces the finding and redacts; chough doctor reaches zero findings on a repo whose source paths embed the host name; the ownership check on affected_paths still passes; tests cover relative vs absolute path matching.

## No-spec Rationale

Not applicable
