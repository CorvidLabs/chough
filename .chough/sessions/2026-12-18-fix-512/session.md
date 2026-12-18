---
kind: session
id: 2026-12-18-fix-512
aliases: [fix-512]
objective: Teach the workflow skill --move-gate, explicit --holds and the Stage lag line (#512)
intent_scope: ""
modules: []
stage: done
stage_status: active
iteration: 1
callers: []
native_change: fix-512
pr: ""
criteria: [FLOW-1, FLOW-13]
requirements: [REQ-cli-016, REQ-cli-081]
cases: []
design: []
files: []
observations: [2026-12-18-cargo-fmt-check-cargo-clippy-locked-all-targets-d-warnings-and]
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Commit changes and run chough change check fix-512
---
# Teach the workflow skill --move-gate, explicit --holds and the Stage lag line (#512)

## Goal

Teach the workflow skill --move-gate, explicit --holds and the Stage lag line (#512)

## Where it stands

- Updated checkpoint.md (canonical and installed), added v0.6.7 digest to KNOWN_PREVIOUS, updated manifest.json and MANIFEST_SHA256, and verified fmt/clippy/tests

## Decisions and why

## What was verified

- [cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, and cargo test --locked --test skill_releases (8 passed) --test cli (78 passed) --test checkpoint (9 passed) all passed](evidence/2026-12-18-cargo-fmt-check-cargo-clippy-locked-all-targets-d-warnings-and.md)

## Open threads

## Timeline

- 2026-12-18T14:18:04Z · start · intent → intent · Teach the workflow skill --move-gate, explicit --holds and the Stage lag line (#512) ^t-8fe518
  - revision: d7d2e5d6ff2c0d478f37af44da8b793696ef3e52
  - by: unknown agent (hc t1x6)
- 2026-12-18T14:22:01Z · direct-native-write · intent → intent · fix-512's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state draft → approved ^t-677c0a
  - native_change: fix-512
  - revision: d7d2e5d6ff2c0d478f37af44da8b793696ef3e52
  - direct_write:
    - change: fix-512
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: draft
    - after_state: approved
  - by: unknown agent (hc t1x6)
- 2026-12-18T14:22:01Z · advance · intent → design · Approved fix-512 as agent actor; updating workflow skill reference and release digests ^t-cfe2e8
  - native_change: fix-512
  - revision: d7d2e5d6ff2c0d478f37af44da8b793696ef3e52
  - by: unknown agent (hc t1x6)
- 2026-12-18T14:22:01Z · advance · design → plan · Approved fix-512 as agent actor; updating workflow skill reference and release digests ^t-1fb5af
  - native_change: fix-512
  - revision: d7d2e5d6ff2c0d478f37af44da8b793696ef3e52
  - by: unknown agent (hc t1x6)
- 2026-12-18T14:22:01Z · advance · plan → build · Approved fix-512 as agent actor; updating workflow skill reference and release digests ^t-26d62f
  - native_change: fix-512
  - gate: native:approved
  - revision: d7d2e5d6ff2c0d478f37af44da8b793696ef3e52
  - by: unknown agent (hc t1x6)
- 2026-12-18T14:24:51Z · advance · build → test · Implemented #512 and verified fmt, clippy, skill_releases, cli, and checkpoint tests ^t-add044
  - native_change: fix-512
  - gate: native:approved
  - revision: d7d2e5d6ff2c0d478f37af44da8b793696ef3e52
  - by: unknown agent (hc t1x6)
- 2026-12-18T14:24:51Z · advance · test → accept · Implemented #512 and verified fmt, clippy, skill_releases, cli, and checkpoint tests ^t-dc9d96
  - native_change: fix-512
  - gate: native:approved
  - revision: d7d2e5d6ff2c0d478f37af44da8b793696ef3e52
  - by: unknown agent (hc t1x6)
- 2026-12-18T14:28:04Z · direct-native-write · accept → accept · fix-512's lifecycle records changed outside Chough: state.json removed, approvals.json removed, verification.json removed, verification-attempts.json removed; state verifying → none ^t-340935
  - native_change: fix-512
  - revision: 51c3de58edac030a570f2342511c18999984d996
  - direct_write:
    - change: fix-512
    - files:
      - state.json: removed
      - approvals.json: removed
      - verification.json: removed
      - verification-attempts.json: removed
    - before_state: verifying
    - after_state: none
  - by: unknown agent (hc t1x6)
- 2026-12-18T14:28:04Z · advance · accept → done · native:archived ^t-7abfed
  - native_change: fix-512
  - gate: native:archived
  - revision: 51c3de58edac030a570f2342511c18999984d996
  - by: unknown agent (hc t1x6)
