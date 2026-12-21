# Chough CI and native closure

CI runs on every push to main, on every pull request, and once a day on main at 05:23 UTC.
The daily run lets the flake window (REQ-cli-062) see macOS and Linux every day even
when nothing merges (REQ-cli-064). A scheduled run has no pull request base and no
previous commit, so the `SpecSync Archive` jobs take its own commit as their trusted
base.

The CI workflow runs `Archive` as a standalone required merge gate: if a pull request
has any open SpecSync change under `.specsync/changes/`, `Archive` fails and `SpecSync
Archive` shards wait behind it until the change is archived. Independently of `Archive`,
CI runs product tests and release builds on Ubuntu and macOS, MSRV checks, formatting,
Clippy, HI, strict 100% SpecSync structural coverage, `Host matrix self-test`, and
`CI gate fixtures` so reviewers see real test and build results while a PR is at
`accept`. There is no Windows job: Chough supports macOS and
Linux, and Windows through WSL 2 with Ubuntu, which the Ubuntu jobs cover as Linux
(FLOW-17; see [Platforms](integrations.md#platforms) for what they do not cover). `CI gate fixtures` exercises native archive
inspection in disposable Git repos. Once `Archive` passes, `SpecSync Archive` checks
that every native scope, including archived history, is authenticated before merge.
Expect a PR with an open change to show `Archive` red and `SpecSync Archive` skipped,
while the product and verification jobs still run.

`Host matrix self-test` runs `tools/host-matrix/selftest.sh` on Ubuntu and macOS. It
drives the host-matrix harness (REQ-cli-066) with its scripted stand-in host, which runs
no model and needs no secrets: once correctly, which must pass, and once per known
fault, each of which must fail on the check that names it. The real agent hosts run
before each release, not in hosted CI ([tools/host-matrix/README.md](../tools/host-matrix/README.md)).

The `SpecSync Archive`, `Fledge / HI / SpecSync`, `Host matrix self-test` and `CI gate fixtures` jobs use
published SpecSync **6.4.4**, its pinned action commit, and the upstream action's
release archive/checksum verification. The action version input is explicit: the
wrapper's default binary trails 6.4.4. The `Archive` job pins the same
commit with `archive-gate-only: 'true'`; 6.1.2 was the first release with that input
(#832). Fledge is 1.8.0, installed by the Fledge Action at its reviewed commit with
`version: v1.8.0` (the GitHub release of the version published to crates.io), and HI
is 0.8.0, installed with `cargo install human-intent --version 0.8.0 --locked`. These
pins match README.md and AGENTS.md;
`tests/package.rs::versions_agree_across_readme_agents_ci_and_specsync_config` fails
when they disagree. The `MSRV / 1.88.0` job runs `cargo test --locked` with
Rust 1.88.0, the `rust-version` in Cargo.toml. Workflow actions are pinned to
verified commit SHAs.

## What the archive jobs check

Two jobs share the word archive. `Archive`, the first job, runs the SpecSync action
with `archive-gate-only: 'true'` and fails while any change under `.specsync/changes/`
is still open. `SpecSync Archive` runs
`.github/scripts/check-specsync-archive.py` after it and is described below.

`SpecSync Archive` is stricter about terminal evidence than Chough's own done gate.
It accepts only `terminal_evidence.validity: authenticated-history`, while
`chough stage advance` into done also accepts `exact` and `successor-covered`, so a
change Chough lets into done can still fail this job.

The inspector runs only native readers: `change audit`, `change list`, and
`change status <ID>`, all using JSON. Audit checks live definitions, policy,
deltas, and current evidence. Any active roster entry blocks Archive, even a
scope-only draft or a change labelled accepted. Disabled bootstrap SDD does not
hide the roster. Missing tools, wrong versions, invalid output, missing/malformed
configuration, degraded inventories, and unavailable history fail the check.

Audit deliberately excludes archived history. The inspector inventories every
archive package and requires native status to report `archived` with
`terminal_evidence.validity: authenticated-history`. It carries lifecycle IDs
from the trusted merge base and every PR commit snapshot forward to the head, so
deleting a scope or archive cannot create a passing empty inventory. Temporary
Git snapshots preserve object history and never execute historical product code.
Source/lifecycle hashes and Git status must remain unchanged by inspection. Later
legitimate source or unrelated commits do not stale an authenticated historical
archive; old behavioral evidence is not re-run against current HEAD.

Hosted CI runs the inspector as four parallel jobs, `SpecSync Archive (1/4)` to
`SpecSync Archive (4/4)`, each with the unchanged 10-minute limit
(`--shard K/4`). Every shard runs the audit, the active-roster check and the version
and protocol checks. Shard K authenticates the archives at positions K, K+4 and so
on, sorted by ID, so the four together authenticate every archive exactly once.
The PR history walk is split the same way (#105). Shard K inventories the revisions at
positions K, K+4 and so on of the trusted base followed by `git rev-list --reverse
base..HEAD`, each once. It refuses any change in them that was omitted instead of
archived, so the four together walk every revision. A change that exists only in
revisions another shard walks is found by that shard alone, which is why all four jobs
must pass. Each shard prints `walked R of T PR revision(s); A of B archive(s)
authenticated` as its coverage. Native reads cost about 0.65 s per historical roster
and seconds to tens of seconds per archive status, which is why the reads are spread
across runners and not skipped (DRIVE-10). Locally the default `--shard 1/1` does all
of it in one run, with unchanged output.

`authenticated-history` is a native structural provenance result. It does not
authenticate a human identity. Actor names, model text, files named review, and
synthetic fixture approvals do not establish genuine human acceptance. The gate
does not run approval, review, check/materialization, ship, finalize, or archive.
Follow actual native status, obtain genuine human review, and finalize before
merging; CI never performs those decisions.

## Local verification

Use Python 3.11 or later and the published SpecSync 6.4.4 executable:

```sh
fledge run ci-archive-fixtures
python3 .github/scripts/check-specsync-archive.py --base <trusted-base-sha>
fledge lanes run verify
```

The fixture task creates real native test lifecycles with clearly synthetic
identities in temporary repositories. It never approves actual Chough changes.
Positive archive results use native historical authentication; broken-tool mocks
are used only for rejection tests. A wrong local binary version is an error;
select the correct tool for that invocation without replacing global tools.

## Flakes and the clean window

Chough 1.0 needs CI green on macOS and Linux, with zero known flakes, for two
consecutive weeks (LIFE-21, bar 2 of [the 1.0 test plan](test-plan-1.0.md#bar-2-zero-known-flakes)).
DRIVE-19 is the rule behind it: a failing test always means something is actually
wrong.

**Filing a flake.** Within a day of any intermittent failure, in CI or locally:

1. Open a GitHub issue labelled `flake`, with the failing run or command, the commit
   and the environment.
2. Record it with `chough bug add --criterion DRIVE-19`, giving the failing run as
   an observation. Then name the issue in the record's Log:
   `chough bug update <id> --note "Tracked by the flake window (DRIVE-19); GitHub #<n>"`.

A test that passed on a retry is itself a finding: file it. Close the issue only
when the fix has merged and main CI has passed on both platforms since.

**The window.** `fledge run flake-window` (REQ-cli-062) reads the CI workflow's runs
for the last 45 days, their jobs, the `flake` issues and `.chough/bugs/`. It writes
nothing and prints a JSON receipt. It needs `gh` with read access to the repository,
and takes about half a minute. These restart the window:

- a CI run on main with any job that did not succeed (failed, cancelled, timed out
  or skipped);
- a rerun of any CI run on any branch (`run_attempt` above 1);
- a filed flake, meaning a `flake` issue or a bug record that names DRIVE-19;
- a full UTC day with no main run whose `Product / ubuntu-latest` and
  `Product / macos-latest` jobs both succeeded.

The verdict is one of three:

- `clean`: no restart in the last 14 days.
- `running`: the receipt names `latest_restart` and gives `clean_from`, the earliest
  time the window can be clean.
- `blocked`: something in `blocked_by` holds the window. Either a flake issue or a
  DRIVE-19 bug record is still open, a closed flake has had no fully green main run
  since it closed, or a flake issue has no bug record naming it as `GitHub #<n>`.

If GitHub cannot be read in full, or a bug record cannot be read, the check exits 2
and gives no verdict. `--require-clean` exits 1 unless the verdict is `clean`. A day
counts only when one main run passed both Product jobs. That run may be a push, the
daily schedule at 05:23 UTC, or a `workflow_dispatch` (REQ-cli-064). A day with no
such green run restarts the window.

To keep proof of a run, save the input as well. Running the script directly prints
only the receipt, while `fledge run` adds its own lines around it. A saved input
recomputes the same receipt at the same bug records. The receipt's `inputs.sha256`
covers the GitHub data, and `inputs.bug_records_sha256` covers the bug records:

```sh
python3 .github/scripts/flake-window.py --save-input flake-input.json > flake-receipt.json
python3 .github/scripts/flake-window.py --input flake-input.json --now <computed_at>
```

The fixtures run in `CI gate fixtures` and locally with
`fledge run ci-flake-window-fixtures`. They use a fake `gh` and no network.

## Required-check recommendation

After these jobs exist on main and the effect on active PRs is reviewed, recommend
requiring these exact contexts:

- `Archive`
- `Product / ubuntu-latest`
- `Product / macos-latest`
- `MSRV / 1.88.0`
- `Fledge / HI / SpecSync`
- `CI gate fixtures`
- `SpecSync Archive (1/4)` to `SpecSync Archive (4/4)`

A CI job and an enforced merge rule are separate. On 2026-10-31 the compact main
branch response reported `protected: true` with empty required-check context and
check arrays. The repository rulesets response was `[]`. The detailed protection
endpoint first returned HTTP 403 to the connected GitHub App. A later read with the
owner's credentials showed required status checks enabled with no contexts or checks
listed, admins included, linear history required and force pushes disallowed; the
effective rules endpoint (including organization rulesets) returned `[]`. No check is
required to merge today (rechecked 2026-11-01: no required contexts or checks, and the
effective rules endpoint returned `[]`), so neither `Archive` nor `SpecSync Archive`
is enforced. The CI workflow changes no branch rules. A separately authorized repository
administrator must verify the effective configuration and activate required
checks after introduction.

## Runtime integration follow-up

The stage-workflow PR (#2) is merged and its native audit task is preserved here.
The stage-gate, stop-during-interval and bounded-process/descendant-output
regressions were added by the bug-fix changes for BUG-0006 to BUG-0011, which are
verified and archived. CI's `verify` lane runs `chough cases check` (profile and
HI/native traceability) and the feature-bug exercise, and the product tests check that
`init` installs the complete skill bundle. Still open: failing when a project has no
case definitions, cold-resume fixtures and checking that recorded evidence is current.
Those planned checks are not reported as green here.
