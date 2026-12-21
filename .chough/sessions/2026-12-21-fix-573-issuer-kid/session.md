---
kind: session
id: 2026-12-21-fix-573-issuer-kid
aliases: [fix-573-issuer-kid]
objective: Describe the current objective before beginning work.
intent_scope: ""
modules: []
stage: accept
stage_status: active
iteration: 1
callers: []
native_change: bind-ml-dsa-65-pubkey-and-kid-to-signed-issuer-key-id-in-corvid-cap-v2
pr: ""
criteria: []
requirements: []
cases: []
design: []
files: []
observations: []
bugs: []
blockers: []
waiting_on_human:
  - gate: Review bind-ml-dsa-65-pubkey-and-kid-to-signed-issuer-key-id-in-corvid-cap-v2
    holds: accept
    drives: review
    opened: 2026-12-21T22:20:10Z
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
---
# Describe the current objective before beginning work.

## Goal

Describe the current objective before beginning work.

## Where it stands

## Decisions and why

## What was verified

## Open threads

## Timeline

- 2026-12-21T22:19:19Z · start · intent → intent · fix-573-issuer-kid ^t-ea3a59
  - revision: 4f54b6f4754481460f70ece7aff2436870c32de3
  - by: unknown agent (hc t2fs)
- 2026-12-21T22:19:19Z · advance · intent → design · Bind ML-DSA-65 pubkey/kid to signed issuer_key_id per corvid-agent review ^t-dfcf33
  - revision: 4f54b6f4754481460f70ece7aff2436870c32de3
  - by: unknown agent (hc t2fs)
- 2026-12-21T22:19:19Z · advance · design → plan · Bind ML-DSA-65 pubkey/kid to signed issuer_key_id per corvid-agent review ^t-d2a9b1
  - revision: 4f54b6f4754481460f70ece7aff2436870c32de3
  - by: unknown agent (hc t2fs)
- 2026-12-21T22:20:09Z · advance · plan → build · Security binding fix and regression tests verified locally (50/50) ^t-941a90
  - native_change: bind-ml-dsa-65-pubkey-and-kid-to-signed-issuer-key-id-in-corvid-cap-v2
  - gate: native:approved
  - revision: 4f54b6f4754481460f70ece7aff2436870c32de3
  - by: unknown agent (hc t2fs)
- 2026-12-21T22:20:10Z · advance · build → test · Security binding fix and regression tests verified locally (50/50) ^t-226362
  - native_change: bind-ml-dsa-65-pubkey-and-kid-to-signed-issuer-key-id-in-corvid-cap-v2
  - gate: native:approved
  - revision: 4f54b6f4754481460f70ece7aff2436870c32de3
  - by: unknown agent (hc t2fs)
- 2026-12-21T22:20:10Z · advance · test → accept · Security binding fix and regression tests verified locally (50/50) ^t-89ad06
  - native_change: bind-ml-dsa-65-pubkey-and-kid-to-signed-issuer-key-id-in-corvid-cap-v2
  - gate: native:approved
  - revision: 4f54b6f4754481460f70ece7aff2436870c32de3
  - by: unknown agent (hc t2fs)
- 2026-12-21T22:20:10Z · gate-opened · accept → accept · Review bind-ml-dsa-65-pubkey-and-kid-to-signed-issuer-key-id-in-corvid-cap-v2 ^t-d82f66
  - native_change: bind-ml-dsa-65-pubkey-and-kid-to-signed-issuer-key-id-in-corvid-cap-v2
  - revision: 4f54b6f4754481460f70ece7aff2436870c32de3
  - holds: accept
  - drives: review
  - by: unknown agent (hc t2fs)
