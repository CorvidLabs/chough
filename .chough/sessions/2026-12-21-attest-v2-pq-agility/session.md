---
kind: session
id: 2026-12-21-attest-v2-pq-agility
aliases: [attest-v2-pq-agility]
objective: Describe the current objective before beginning work.
intent_scope: ""
modules: []
stage: accept
stage_status: active
iteration: 1
callers: []
native_change: add-corvid-cap-v2-hybrid-ed25519-ml-dsa-65-pq-signing-and-detached-attach-sig-to-chough-attest
pr: ""
criteria: []
requirements: []
cases: []
design: []
files: []
observations: [2026-12-21-tests-attest-rs-3-3-including-hybrid-ml-dsa-65-pq-tamper]
bugs: []
blockers: []
waiting_on_human:
  - gate: Review add-corvid-cap-v2-hybrid-ed25519-ml-dsa-65-pq-signing-and-detached-attach-sig-to-chough-attest
    holds: accept
    drives: review
    opened: 2026-12-21T22:02:16Z
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
---
# Describe the current objective before beginning work.

## Goal

Describe the current objective before beginning work.

## Where it stands

## Decisions and why

## What was verified

- [tests/attest.rs (3/3 including hybrid ML-DSA-65, PQ tamper, downgrade protection, revocations.json, detached prepare/attach-sig), tests/docs.rs (23/23), tests/output_safety.rs (9/9), tests/package.rs (38/38), fmt, clippy passed](evidence/2026-12-21-tests-attest-rs-3-3-including-hybrid-ml-dsa-65-pq-tamper.md)

## Open threads

## Timeline

- 2026-12-21T21:59:14Z · start · intent → intent · attest-v2-pq-agility ^t-ba4b0e
  - revision: 26a4d6a46c7ffb22173e0003101507e3a1d80aad
  - by: unknown agent (hc t2fs)
- 2026-12-21T21:59:14Z · advance · intent → design · Approved PQ RFC and hybrid ed25519+ml-dsa-65 implementation; no visual design ^t-6c2698
  - revision: 26a4d6a46c7ffb22173e0003101507e3a1d80aad
  - by: unknown agent (hc t2fs)
- 2026-12-21T21:59:14Z · advance · design → plan · Approved PQ RFC and hybrid ed25519+ml-dsa-65 implementation; no visual design ^t-3ba5d4
  - revision: 26a4d6a46c7ffb22173e0003101507e3a1d80aad
  - by: unknown agent (hc t2fs)
- 2026-12-21T22:02:16Z · advance · plan → build · Implementation, RFC, Mermaid diagrams, and 73/73 tests verified locally ^t-1d2826
  - native_change: add-corvid-cap-v2-hybrid-ed25519-ml-dsa-65-pq-signing-and-detached-attach-sig-to-chough-attest
  - gate: native:approved
  - revision: 26a4d6a46c7ffb22173e0003101507e3a1d80aad
  - by: unknown agent (hc t2fs)
- 2026-12-21T22:02:16Z · advance · build → test · Implementation, RFC, Mermaid diagrams, and 73/73 tests verified locally ^t-e89b07
  - native_change: add-corvid-cap-v2-hybrid-ed25519-ml-dsa-65-pq-signing-and-detached-attach-sig-to-chough-attest
  - gate: native:approved
  - revision: 26a4d6a46c7ffb22173e0003101507e3a1d80aad
  - by: unknown agent (hc t2fs)
- 2026-12-21T22:02:16Z · advance · test → accept · Implementation, RFC, Mermaid diagrams, and 73/73 tests verified locally ^t-91fb49
  - native_change: add-corvid-cap-v2-hybrid-ed25519-ml-dsa-65-pq-signing-and-detached-attach-sig-to-chough-attest
  - gate: native:approved
  - revision: 26a4d6a46c7ffb22173e0003101507e3a1d80aad
  - by: unknown agent (hc t2fs)
- 2026-12-21T22:02:16Z · gate-opened · accept → accept · Review add-corvid-cap-v2-hybrid-ed25519-ml-dsa-65-pq-signing-and-detached-attach-sig-to-chough-attest ^t-360dab
  - native_change: add-corvid-cap-v2-hybrid-ed25519-ml-dsa-65-pq-signing-and-detached-attach-sig-to-chough-attest
  - revision: 26a4d6a46c7ffb22173e0003101507e3a1d80aad
  - holds: accept
  - drives: review
  - by: unknown agent (hc t2fs)
