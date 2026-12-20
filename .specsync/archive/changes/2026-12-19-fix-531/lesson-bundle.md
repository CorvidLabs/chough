# Lesson bundle: fix-531

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 531
- **Kind**: BugFix
- **Specs**: cli
- **Paths**: src/change.rs, src/main.rs, src/doctor.rs, fledge.toml, tests/audit.rs, tests/next.rs, tests/doctor.rs, docs/cli.md, specs/cli/requirements.md, specs/cli/history/fix-531.md, changelog.d/2026-12-19-fix-531.md
- **Acceptance**: With another change open on the base besides the session's native change, chough change audit runs specsync change audit, keeps its stdout, stderr and exit code unchanged, and appends an attribution block: each finding is labeled with the owning open change's id; a finding owned by a change other than the session's carries a 'not yours' marker and advises waiting for or asking that change's owner instead of editing it from this session; a finding owned by the session's change is marked as this session's and names the chough wrapper command that fixes it; each path of a path-coverage finding is attributed to the open change that declares it, or marked unattributed when none does. chough next and chough doctor give the same attribution for the same findings, chough doctor reporting them as an advisory finding that never fails the run. When no change other than the session's is open, or the audit reports no findings, no attribution lines are added and every command's output and exit code are as before. Tests fail without the change and pass with it: a finding for another open change is labeled not yours with its id, a finding for the session's change is marked as its own, a path-coverage finding splits per declaring change, and a single-change tree's output is unchanged.

## Evidence

- Verification commit: `a09f6c21023290b6d99f65fa2e41e80850d9424b`
- Base commit: `26da0a7811c37e471dc0c35dbab2a8f0984d2af6`
- Verified by: `specsync check --spec cli`

## From the change's context.md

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

## From the change's design.md

# Design

One shared attribution function, three surfaces, no new module file (coverage
stays 100% without touching `specs/cli/cli.spec.md`'s files list):

1. `src/change.rs` grows the attribution core and the `chough change audit`
   wrapper:
   - open changes are read from the local `.specsync/changes/<id>/state.json`
     files (`id`, `affected_paths`, `state`) — no native read;
   - `attribute_lines` classifies each audit finding line: `error:`/`warning:`
     whose named token is an open change id belongs to that change (the session's
     native change is "yours", any other is "not yours"); the path-coverage line
     splits its path list and attributes each path to the change declaring it;
     anything else stays unattributed and is never rewritten;
   - the wrapper runs `specsync change audit`, passes its stdout, stderr and exit
     code through unchanged (DRIVE-20), then appends the attribution block.
2. `fledge.toml`: the `audit` task becomes `chough change audit`, so the ci,
   verify and pre-push lanes label findings.
3. `src/main.rs` (`chough next`): when at least one open change other than the
   session's native change exists, next runs the audit once natively and reports
   the same attribution in its view and text; otherwise nothing changes and no
   extra native read happens. The help text and docs say so (FLOW-18).
4. `src/doctor.rs`: the same conditional native audit feeds an advisory
   `audit_attribution` finding that lists each other-change finding with its
   owner and the wait-or-ask advice, and never makes `chough doctor` exit 1.

Old input still passes: a clean audit, a single-change tree, or unrecognized
lines produce no attribution lines and no behaviour change.

## From the change's testing.md

# Testing

Red first: `tests/audit.rs` is written against main and fails (the attribution
does not exist), then passes after the change. The tests use the fixture's
stubbed `specsync` for the command surfaces and fixture text for the parser, so
no real SpecSync run is needed; the real two-change tree reproduces the issue
live before the fix and shows the attributed output after it.

Cases (`.chough/cases/cli.audit-attribution.cases.toml`) accept REQ-cli-086:

- another change's finding is labeled with its id and `not yours` with the
  wait-or-ask advice, and the wrapper still exits with SpecSync's code;
- the session's own finding is marked as this session's with the chough wrapper
  fix command;
- a path-coverage finding splits per declaring change, unknown paths unattributed;
- a single-change tree and a clean audit add no attribution lines (old input
  passes);
- unrecognized audit lines stay unattributed and are never rewritten.

Repository checks: `fledge run fmt`, `cargo test --locked`, `fledge run lint`,
`chough cases run`, and `chough change audit` dogfooded against the real
`fix-531` + `other-work` tree (issue #531's reproduce steps).

## Where these lessons go

- `specs/cli/cli.3md`
