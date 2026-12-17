## Modified

### REQUIREMENT REQ-cli-005

Validate traceability. The helper SHALL validate observation criterion IDs, requirement IDs and contract paths against their native records before recording. A requirement's module is the spec folder `specs/<module>/` its ID names in `REQ-<module>-<n>`; when no folder has that exact name, it SHALL be the one folder under `specs/` whose name reads as `<module>` with each `_` taken as `-`, as SpecSync spells such IDs (#397). A requirement that the active session's native change adds or modifies in its deltas SHALL count as resolved, as it does for a case run, so evidence can be recorded before `specsync change check` materializes it. `chough evidence add` SHALL require at least one `--criterion`, and `--requirement` and `--contract` SHALL be optional, each validated when given. A refused requirement link SHALL name the companion files and the native change's deltas searched and a likely cause with its fix: the module whose companion holds the ID when it belongs to another module, otherwise a typo. The helper SHALL NOT accept an unresolved link. Trace: LIFE-1, LIFE-2, LIFE-5, FLOW-7.

#### Acceptance Criteria

- Unknown active HI IDs or absent native requirement IDs are refused; observation IDs cannot overwrite prior observations.
- Observations are unauthenticated claims, including those labelled human or delivery observations.
- A requirement of another module is refused with that module and the fix named; a typo and an unmaterialized delta ID are refused with the check-first hint.
- With a requirement that only the active session's native change adds in its deltas, `chough evidence add --requirement <it>` records; a requirement in neither the companions nor the deltas is refused naming both.
- `chough evidence add` with `--criterion` and no `--requirement` or `--contract` records; without `--criterion` it is refused.
- With the module in `specs/hash_cache/`, `chough evidence add --requirement REQ-hash-cache-<n>` records, and a refusal for another module's link names `hash_cache`.
