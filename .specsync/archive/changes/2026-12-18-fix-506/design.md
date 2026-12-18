---
change: fix-506
artifact: design
---

# Design

- **`--move-gate` (src/checkpoint.rs):** a new `checkpoint` flag taking the gate text;
  `--holds` is required with it and `--drives` defaults to `Drives::default_for` of the
  new stage. It rewrites the gate's `GateMeta` in place, keeps it in `awaiting_human`,
  and queues one `gate-moved` Timeline entry with `holds` and `drives`. Conflicts with
  `--awaiting-human`, `--clear-awaiting-human` and `--close-gate`.
- **Timeline kind `gate-moved` (src/stage.rs, src/timing.rs):** accepted by `is_kind`,
  allowed to carry `holds`/`drives`, skipped by timing like `correction`, so a gate's
  waiting time still runs from its `gate-opened` to its `gate-closed`. A new kind rather
  than a second `gate-opened`: timing reads a second open as "cleared without a record".
- **`refused:gate-holds-unstated` (src/checkpoint.rs):** checked before anything is
  written, only when `--drives` is given without `--holds` and disagrees with the
  current stage's step.
- **Stage lag (new src/drift.rs):** one pure function from native state, current stage
  and open gates to an optional note; `next` uses the status it already read, and
  `change approve`/`check` read status once after a successful native step and print
  the note on stderr. It never writes.
