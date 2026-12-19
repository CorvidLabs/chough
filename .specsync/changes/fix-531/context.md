---
change: fix-531
artifact: context
---

# Context

gh issue #531 (Jackdaw process audit wave 1): when another branch's open SpecSync
change is already on the base, `specsync change audit` — the verify lane's `audit`
step — reports its problems beside the session's own, with nothing saying which
change is whose. The suggested fix is a raw `specsync change new`, and a
path-coverage line can name a path the session's own change declares, so the
finding misleads as well as misdirects.

Reproduced on this checkout (chough at 26da0a78, specsync 6.4.1) with a draft
`other-work` change beside `fix-531`: audit exits 1 and prints
`error: <id>: <message>` lines for each change on stderr, plus
`error: meaningful changed paths are not covered by an active change: <paths>`
with indented `cover them:` / `no spec text changes:` continuation lines that
suggest the raw specsync command. The same strings appear in
`--format json` under `report.errors`.

Constraints: `chough next` promises one native status read and a fast answer
(DRIVE-2, DRIVE-15), so the extra audit read must happen only when another
change is actually open. `chough doctor` findings are advisory when they only
report (relayed_approvals precedent). The repo's local-agent rules forbid
hand-editing `specs/*/requirements.md`; SpecSync materializes the delta.

Lesson (chough #543, 2026-12-19): this change first materialized
REQ-cli-083, but 083–085 had already been claimed independently by three
concurrent changes on other branches (fix-524, fix-528, fix-526; main's max
was 082) — requirement-ID allocation has no cross-branch registry, so the
collision only surfaced when the branches met. Resolution: senior-wins —
083 stayed with fix-524 and this change renumbered mechanically to the next
free id, REQ-cli-086, across the delta heading, the materialized spec heading,
the cases TOML links, docs, and code comments; because SpecSync binds an
approval to the delta bodies, the renumber changed the delta after approval and
`chough change check` refused (`semantic delta for cli changed after approval`)
until orc t1x6 re-approved at a close-gate on Leif's standing words. The old
session completed entry was withdrawn the append-only way (`chough checkpoint
--remove-completed` marks it `(withdrawn)`; nothing is edited or removed), and
generated verification and case-evidence records keep the old id as the history
of the runs under it. Before materializing a new requirement id, check it
against every open change's claimed ids and main's max, not just this tree.