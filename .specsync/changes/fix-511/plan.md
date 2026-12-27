---
change: fix-511
artifact: plan
---

# Plan

## Approach

Add `chough change send-back` to `src/change.rs` as a new `ChangeCommand` variant,
built as a near-copy of the existing `approve` path (REQ-cli-071) so the two relays
share one grammar:

- A `SendBack(SendBackArgs)` variant with `--actor`, `--words`, `--where`, `--reason`
  (all required), plus `--recorded-by`, `--via`, `--note` (optional), matching
  `ApproveArgs` field for field and adding `reason`.
- A `send_back()` function mirroring `approve()`: `refuse_unshowable` on the id;
  collect missing/blank required flags and refuse as `refused:incomplete-relay`
  before SpecSync runs; default `--recorded-by` to `chough <version>`; `guard_text`
  the actor and the composed reason (leak/control-character refusal, `--redact`
  replacement with the count said on stderr); resolve the actor through
  `crate::humans::resolve` like a gate close (#475); capture the direct-write
  baseline (REQ-cli-060); run `specsync change send-back <id> --actor <native_actor>
  --reason <composed>`; pass stdout/stderr/exit code through unchanged.
- A `send_back_reason()` helper composing the reason: `reason=<the human's reason>;
  relayed=<channel>; decided-by=<name>; words=<verbatim>; where=<citation>;
  recorded-by=<agent>[; note=<extra>]` — the leading `reason=` field carries the
  re-scoping reason, then REQ-cli-071's relay fields in the same order and joining.

## Out of scope

- The first suggested fix of #511 (pre-approval `change ready` companion-path
  advisories): already shipped in v0.6.8 (#515).
- Changing `specsync` itself, the `Drives` enum, or the gate/checkpoint surface: the
  relay fields are the gate, exactly as for `chough change approve`. A new `Drives`
  value would duplicate SpecSync state (DRIVE-20).
- Rewriting the existing `approve` path or any other change step.
- Do not push, open a PR, or drive `specsync change` directly.

## Steps

1. Add the `SendBack` variant and `SendBackArgs`; wire it in `run()`.
2. Add `send_back()` and `send_back_reason()` beside `approve()`/`relay_note()`.
3. Add tests to `tests/change.rs` following the `approve_*` tests' style.
4. Add a cases file `.chough/cases/cli.send-back-gate.cases.toml`.
5. Add the changelog fragment `changelog.d/2026-12-27-fix-511.md`.
6. Update `docs/cli.md` (the change-step table and the relay-command table).
7. Run `fledge run fmt`, `fledge run test`, `fledge run lint`, `fledge lanes run
   verify`, and the touched cargo tests.

## Risks

- Low: the change is additive to `src/change.rs` and `tests/change.rs`. The main
  risk is drift from the `approve` path it copies; keeping the two side by side and
  reusing `relay_note`'s field order limits it. Tests pin the exact argv, the
  refusals, actor resolution and byte-for-byte passthrough, so a regression in the
  shared helpers is caught.

## Constraints consulted

- REQ-cli-071 (the relayed-approval pattern this mirrors), REQ-cli-057 (leak and
  unshowable-argument checks, `--redact`), REQ-cli-060 (direct-write baseline),
  #475 (one identity rule for actor resolution), DRIVE-20 (chough drives SpecSync;
  no direct `specsync change` for a wrapped step), CLI-5 (the captured intent).
- Lesson: the change's delta is frozen at approval, so `change check`, not
  `change status`, detects drift.