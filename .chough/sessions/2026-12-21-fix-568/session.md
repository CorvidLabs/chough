---
kind: session
id: 2026-12-21-fix-568
aliases: [fix-568]
objective: attest keygen refuses a key path inside a repository or over an existing key, and key seeds count as leaks (#568)
intent_scope: ""
modules: []
stage: accept
stage_status: active
iteration: 1
callers: []
native_change: fix-568
pr: ""
criteria: [LIFE-26]
requirements: []
cases: [TC-cli-attest-key-guards, TC-records-key-seed-leak]
design: []
files: []
observations:
  - 2026-12-21-tc-cli-attest-key-guards
  - 2026-12-21-tc-records-key-seed-leak
  - 2026-12-21-tc-cli-attest-key-guards-2d89f9
  - 2026-12-21-tc-records-key-seed-leak-6bade8
bugs: []
blockers: []
waiting_on_human:
  - gate: Implementation review of fix-568
    holds: accept
    drives: review
    opened: 2026-12-21T22:08:23Z
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
---
# attest keygen refuses a key path inside a repository or over an existing key, and key seeds count as leaks (#568)

## Goal

attest keygen refuses a key path inside a repository or over an existing key, and key seeds count as leaks (#568)

## Where it stands

## Decisions and why

## What was verified

- [Ran cargo test --locked --test attest -- --exact keygen_refuses_an_existing_key_and_a_path_inside_a_repository for TC-cli-attest-key-guards: failed (exit 101, tests run 1).](evidence/2026-12-21-tc-cli-attest-key-guards.md)
- [Ran cargo test --locked --test attest -- --exact a_key_seed_is_refused_as_a_leak_and_redacted_under_redact for TC-records-key-seed-leak: failed (exit 101, tests run 1).](evidence/2026-12-21-tc-records-key-seed-leak.md)
- [Ran cargo test --locked --test attest -- --exact keygen_refuses_an_existing_key_and_a_path_inside_a_repository for TC-cli-attest-key-guards: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-attest-key-guards-2d89f9.md)
- [Ran cargo test --locked --test attest -- --exact a_key_seed_is_refused_as_a_leak_and_redacted_under_redact for TC-records-key-seed-leak: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-records-key-seed-leak-6bade8.md)

## Open threads

## Timeline

- 2026-12-21T21:57:40Z · start · intent → intent · fix-568 ^t-971495
  - revision: d91fef42e4c623357397e17b1e18dc2109731a17
  - by: claude-code (hc t2gc)
- 2026-12-21T21:57:40Z · advance · intent → design ·  ^t-61cc44
  - revision: d91fef42e4c623357397e17b1e18dc2109731a17
  - by: claude-code (hc t2gc)
- 2026-12-21T21:57:40Z · skip · design → plan · CLI refusals and docs only; nothing visual ^t-6c9f62
  - revision: d91fef42e4c623357397e17b1e18dc2109731a17
  - by: claude-code (hc t2gc)
- 2026-12-21T21:59:13Z · advance · plan → build · native:approved ^t-0f2b4f
  - native_change: fix-568
  - gate: native:approved
  - revision: d91fef42e4c623357397e17b1e18dc2109731a17
  - by: claude-code (hc t2gc)
- 2026-12-21T22:08:11Z · advance · build → test · native:approved ^t-78ec9b
  - native_change: fix-568
  - gate: native:approved
  - revision: d91fef42e4c623357397e17b1e18dc2109731a17
  - by: claude-code (hc t2gc)
- 2026-12-21T22:08:23Z · advance · test → accept · native:verifying ^t-288c06
  - native_change: fix-568
  - gate: native:verifying
  - revision: d91fef42e4c623357397e17b1e18dc2109731a17
  - by: claude-code (hc t2gc)
- 2026-12-21T22:08:23Z · gate-opened · accept → accept · Implementation review of fix-568 ^t-7745ff
  - native_change: fix-568
  - revision: d91fef42e4c623357397e17b1e18dc2109731a17
  - holds: accept
  - drives: review
  - by: claude-code (hc t2gc)
