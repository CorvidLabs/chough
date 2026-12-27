---
change: fix-511
artifact: testing
---

# Testing

Tests in `tests/change.rs`, mirroring the `approve_*` tests (the stub `specsync`
records its argv and cwd; `SYNTHETIC-human` is the configured test human):

- `send_back_runs_specsync_with_the_relay_in_the_reason` — with the required fields,
  SpecSync runs exactly `change send-back <id> --actor <native actor> --reason
  <composed>`, the reason's fields in order and joined by `; `, in `--root`. Fails
  without the change: the subcommand does not exist.
- `send_back_defaults_the_recorder_to_the_chough_version` — without `--recorded-by`
  the reason names `chough <version>`; without `--note` the reason holds no `note=`.
- `send_back_refuses_before_running_without_the_relay` — each required flag absent
  or blank, and a present but blank `--recorded-by`/`--via`, refuses as
  `refused:incomplete-relay` naming the flag and `chough change send-back`, and the
  stub never runs.
- `send_back_resolves_the_actor_like_a_gate_close_does` — an unconfigured actor
  refuses as `refused:human-identity-unknown` before SpecSync runs; a configured one
  runs the native send-back as that human's SpecSync actor while the reason keeps the
  name given.
- `send_back_passes_specsync_output_and_exit_code_through` — stdout, stderr and exit
  codes 0, 1 and 3 pass through byte for byte.
- `send_back_refuses_a_leaking_argument_before_specsync_runs` — a credential in the
  id refuses as `refused:unshowable-argument`; a leak in the actor, words or reason
  refuses as `refused:leak` (replaced, with the count said, under `--redact`); a
  control character refuses as `refused:control-character`.

Old-input compatibility: `approve` and every other change step keep their exact
behaviour; the existing `approve_*` tests and the `steps()` table must still pass
unchanged.

Repository checks: `fledge run fmt`, `fledge run test`, `fledge run lint`,
`fledge lanes run verify`, and `cargo test --test change`. Case definitions in
`.chough/cases/cli.send-back-gate.cases.toml`, run with `chough cases run`.