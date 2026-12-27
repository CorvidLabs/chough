# Chough

**A portable development workflow kit for coding agents: skills, human intent, specs, testing, and local context for resumable work.**

[![crates.io](https://img.shields.io/crates/v/chough.svg)](https://crates.io/crates/chough)
[![CI](https://github.com/CorvidLabs/chough/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/CorvidLabs/chough/actions/workflows/ci.yml)
[![MSRV 1.88](https://img.shields.io/badge/MSRV-1.88-blue.svg)](Cargo.toml)
[![License: MIT](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

Chough (pronounced **chuff**, as in *chuffed*: how you feel when it merges) is a
portable agent skill with a small Rust helper. It is current-agent-first and
agent-neutral: the same skill and records are meant for
capable GPT/Codex, Claude, Grok, Kimi and local-model hosts. You keep working with
the agent you already use. Chough gives it a shared stage workflow
and a checkpoint in plain project files. HI keeps the human's wording and criterion
IDs, SpecSync owns contracts and the native change lifecycle, and Fledge runs tasks.
Chough records what stage work is in, what was decided, what was actually checked
(with the revision and environment), which bugs are open, and the next valid action.

![Chough and the tools that own its records](docs/diagrams/ownership.svg)

Chough is a public CorvidLabs repository. Release history is in
[CHANGELOG.md](CHANGELOG.md). Nothing is hosted or deployed.

## How Chough works

Give your agent a goal; it drives the workflow using Chough. The agent you are
already talking to runs HI, SpecSync and Fledge itself while following the skill,
and Chough keeps the checkpoint that lets any agent resume. There is no separate
auto-driver: nothing runs the pipeline unattended, and no stage advances itself.
The agent moves stages with `chough stage …`, and native SpecSync status, not a
saved label, decides what each move is allowed to do. The loop is:

1. You state the goal; the agent captures it in HI. Where intent or authorization
   already exists, it is used; you are asked only when a real decision is missing.
2. The agent drafts the native SpecSync change, filling its technical interview
   fields from your intent and the repository. You approve scope once, where your
   prior or standing authorization does not already cover it. When you decide at
   that gate, Chough records SpecSync's approval in your name, from your configured
   identity; when earlier authorization covers it, the agent records the approval
   in its own name and quotes you.
3. The agent builds, tests and advances the stages.
4. You review the implementation. Your decision at the review gate records
   SpecSync's review in your name, and the agent ships, closing the gate with your
   words as a relayed claim.

`chough next` tells the agent (or you) the focused next valid action; it is
routing guidance, not an unattended runner. `chough change new/answer/check/status`
pass SpecSync's output, refusals and exit code through unchanged and write nothing
under `.chough/`; `chough change audit` does the same for SpecSync's audit and appends,
when another change is open on the base, an attribution block that names the open change
each finding belongs to; `chough change approve` does the same for a relayed human
approval of the change definition, carrying the relay's fields in SpecSync's note;
only `chough change ship` also closes the review gate and moves
the session to done. `chough change ready <id>` lists everything still missing
before approval, names each fix and writes nothing. What you always decide yourself: the intent, any visual
design, scope when authority is missing, implementation acceptance, merge, and any
release or deploy.

## Install

Chough needs Rust 1.88 or later. Install a released version from crates.io (the
releases are listed in [CHANGELOG.md](CHANGELOG.md)):

```sh
cargo install chough --locked
chough --help
```

To run unreleased work from main, install from the repository:

```sh
cargo install --git https://github.com/CorvidLabs/chough --locked
```

or from a clone:

```sh
git clone https://github.com/CorvidLabs/chough.git
cd chough
cargo install --path . --locked
```

The skill bundle is embedded in the binary; `chough init` copies it into your
project.

## Install the toolchain

Chough works with HI, SpecSync and Fledge. One command installs the versions CI
uses:

```sh
cargo install --locked human-intent@1.0.0 fledge@1.8.0 specsync@6.6.0
```

This command needs Rust 1.89 or later, because SpecSync 6.6.0 declares it. Cargo
skips a tool already installed from crates.io at that version and replaces a
different version (`--force` reinstalls). The binaries are `hi`, `fledge` and
`specsync`. Install Chough itself as shown in [Install](#install).

## Start here

For a new project without them, the order is: write the intent as an HI file and run
`hi check`; create each module's contract with `specsync init` and `specsync scaffold
<module>`; turn SpecSync's change gates on with `specsync change adopt` (`specsync init`
leaves them off, and until then stage moves pass ungated); then run `chough init` as
below. [New project](docs/walkthrough.md#new-project) walks through each step, and
[A new project and its first change](docs/cli.md#a-new-project-and-its-first-change)
shows a minimal HI file, a baseline `specs/<module>/requirements.md` and what a
change's delta looks like. In a Git project with HI criteria and SpecSync
module contracts:

```sh
chough init --objective "Free shipping from fifty dollars" \
  --intent-scope CHECKOUT --module shipping --host claude
chough next --environment local
```

The project can be the top of its Git repository or a folder inside it, so one repository
can hold several projects, each with its own records. Run Chough from the project's
folder or pass `--root`.

`init` never overwrites existing files. With `--objective` it creates the first
session, `.chough/sessions/<date>-<slug>/session.md`, whose front matter is the
checkpoint; it writes the reading guide `.chough/README.md`, creates the librarian's
`knowledge/` directory (on by default) and copies the skill bundle into each requested
host's project skill directory: `openai` (the default) and `claude` share
`.agents/skills`, and `gemini`, `codex`, `cursor` and `grok` use `.gemini/skills`,
`.codex/skills`, `.cursor/skills` and `.grok/skills`. Claude Code 2.1.316 did not
discover `.agents/skills` alone, so `init --host claude` prints a `CLAUDE.md` line
pointing at `.agents/skills/chough-workflow/SKILL.md` as `claude_md`, and does not
write it (see [integrations](docs/integrations.md)). Start each later change with
`chough session new <change-id>`. Kimi Code CLI uses the existing `openai`
installer value and discovered `.agents/skills/chough-workflow/SKILL.md` in one
observed run, and no run has exercised `gemini`. Google Antigravity read the skill
from `.agents/skills` in one run reported narratively in closed PR #20 and not
independently verified. `chough next`
prints the focused next action as text (`--json` for compact JSON); `chough status`
is the full JSON report. Then ask your agent in plain language, for example "Use the
Chough workflow to add free shipping at fifty dollars", or give it
[the skill](skills/chough-workflow/SKILL.md) directly.

Give Chough the goal and authorization, then review the PR. For example: "Work
through these tickets, make the needed changes and deliver PRs." The current agent
runs HI, SpecSync and Fledge internally and records the applicable human authority.
When an explicit prior or standing instruction covers the concrete change, it uses
that authorization without asking you to repeat permission for each internal tool
step. It asks when a consequential decision or permission is still missing. Native
checks and your separate implementation acceptance and merge decision remain.

Every gate you decide is recorded in your name, whatever it drives: your intent and
design approvals as much as the scope and review gates, where Chough also records
SpecSync's approval or review as you. So Chough needs to know who you are before the
first gate. Add yourself once, in `chough/identity.toml` under your
configuration directory (`$XDG_CONFIG_HOME`, by default `~/.config`), or for one
project in `.chough/local/identity.toml`, which is never committed:

```toml
[[human]]
name = "<how records show you>"
aliases = ["<another name you go by>"]
specsync_actor = "<the actor SpecSync records for you>"
```

Chough refuses a decision by someone it cannot find there
(`refused:human-identity-unknown`) at every gate, with or without `--no-native`; it
never guesses or falls back to an agent.

To resume, either run `chough next --environment local` yourself and paste its
output to the agent, or tell the agent: "Read AGENTS.md, run
`chough next --environment local` and follow
[the skill](skills/chough-workflow/SKILL.md)." The agent re-checks native state,
evidence freshness, open bugs and pending human decisions itself; a saved stage or
next action is a suggestion it verifies, not a command it obeys blindly.

## What a project holds

```text
.chough/
  README.md                         one-screen guide to this tree
  preferences.json                  standing preferences
  cases/*.cases.toml                case definitions
  sessions/<date>-<slug>/           one folder per open session
    session.md                      checkpoint (front matter), story and Timeline
    evidence/                       one Markdown entry per observation, and up to
                                    5 small key screenshots
    agent/                          working files and the inbox
  archive/sessions/<date>-<slug>.md one story per finished session, kept for good
  archive/migrations/               the receipt of a migration from 0.5.x
  bugs/<date>-<slug>.md             one file per bug, with an append-only Log
  local/                            this worktree only, never committed: the active
                                    session, the lock, raw logs, external artifact
                                    paths, identity, gate lists
knowledge/
  index.md                          the reading guide, generated
  journal/                          short dated posts and their Atom feed
  lessons/                          lessons that span projects
```

Every record is one Markdown file with YAML front matter, named by its date and a
slug, and the file is the record. You can read and edit it; Chough keeps any front
matter key it does not know and every line you write outside the sections it appends
to. Committed records never hold a local path, user or host name, email or
credential: a write that would is refused as `refused:leak` (`--redact` stores a
placeholder instead). Intent stays in `hi/`, contracts in `specs/` and change history
in `.specsync/archive/`; Chough links them and never copies them.

To upgrade a project from Chough 0.5.x, upgrade every agent's Chough first, because
Chough 0.5.x cannot read 0.6.0 records. Then, with no native change open, run
`chough migrate` to preview the plan (as text; `--json` prints it as JSON), and with
the human's consent run the
`chough migrate --apply <digest> --consent "<who, their words, where>"` command it
prints. It applies exactly the previewed plan, writes a receipt in
`.chough/archive/migrations/` and keeps every old ID as an alias. It leaves the
installed skill copy as it is, so when its follow-ups name `chough skill update`, run
that next. Until a project migrates, every other command refuses with
`refused:unmigrated`.

## The loop

![Stages, backtracking and side stages](docs/diagrams/stages.svg)

| Stage | What happens | Who decides |
|---|---|---|
| intent | Capture wants in HI, derive an FRD, synthesize role reviews | The human approves the intent as a whole |
| design | Only for visual changes: one local HTML/CSS prototype and its companion | The human approves the render and notes together |
| plan | Agent prepares the native change and records applicable authority | Existing human authorization or one scope decision |
| build | Implement the approved tasks through Fledge | Agent, within scope |
| test | Focused cases for the affected criteria; three tracks | Evidence, not opinion |
| accept | Present evidence; native review, then same-PR archive | The human reviews the implementation |
| release | Optional, only on request or a standing setting | The human |

An active stage can iterate or pause. An active main stage after intent can go back,
and one before done, or release, can be skipped with a reason. A paused stage resumes,
and reset works from any stage, including a paused or side stage.
Side stages for bugs, optional repeated validation and the librarian (on by default) return
to their caller. Stage gates read native SpecSync state, never a saved label:
reaching build needs a valid scope approval, reaching test or accept needs a valid
approval or an authenticated archive, and reaching done needs an authenticated native
archive. A gate that cannot read native state refuses, and so does one with SpecSync
configured but no native change recorded (`refused:no-native-change`); a project
without SpecSync configured, or with SDD disabled, is not gated.

## What the helper does

| Command | Purpose |
|---|---|
| `init`, `skill status/update/remove-legacy` | Install the skill per host without overwriting edits; remove a legacy `.claude/skills` copy explicitly |
| `next`, `status`, `context` | Resume: stage, gates, freshness, open bugs, focused sources |
| `checkpoint` | Keep the checkpoint; open human gates that hold a stage and drive SpecSync's approval or review; record a human's gate decision, which runs that step in their name |
| `migrate` | Preview the one-way upgrade of a 0.5.x project, then apply the previewed plan with the human's consent |
| `session new/use/list/close/finish/shelve`, `inbox add/list/fold` | One session folder per change or objective, archived as one story when it finishes; subagents report through a create-only inbox |
| `doctor` | Find, and with `--fix` repair, the Chough debt that stops a fresh worktree from entering Chough; no flag or `--dry-run` only reports |
| `gate list/record` | Number the open human gates, each with a one-screen summary and its digest, and record one relayed reply for listed gates only |
| `attest keygen/approve/attach-sig/delegate/verify-chain/anchor-note/sign/verify` | Ed25519 and hybrid `ed25519+ml-dsa-65` (FIPS 204 PQ) Algorand-native keypairs, offline delegated human approval chains (`corvid-cap/v1` and `corvid-cap/v2`), detached `--prepare`/`attach-sig` hardware-wallet signing, deterministic Algorand MainNet anchor notes, and tamper-checked commit attestations in `refs/notes/attest` |
| `change new/answer/check/status/ready/approve/send-back/ship/audit` | Run SpecSync's change new, answer, check (with `--commit`) and status steps, passing their output, refusals and exit code through unchanged; `ready` lists everything still missing before approval and names each fix, writing nothing; `approve` records a relayed human approval of the change definition with its relay fields in SpecSync's note; `send-back` records a relayed human send-back of an approved change with the reason and the relay fields in SpecSync's reason; `audit` runs SpecSync's audit and, when another change is open on the base, appends an attribution block saying whose change each finding belongs to; `ship` ships after the review, closes the review gate with its relay and moves to done |
| `ci check` | Read-only CI process gate verifying that code/config diffs carry a Chough session, SpecSync change, and cited HI criterion ID, with docs-only pass, explicit waivers, and `--json` output |
| `stage …` | Show, advance (one stage or `--to` several), skip, iterate, back, reset, pause, resume, enter and return, and backfill a move that already happened |
| `history show` | Show the active session's Timeline, or the newest archived story's |
| `correct` | Correct an earlier Timeline entry by appending a linked correction; history is never rewritten |
| `cases check/list/select/run/record` | Validate and list `chough-testing/1` definitions, select focused cases, record honest outcomes |
| `evidence add` | Record an observation as an entry of the active session, with its revision, inputs, environment and artifacts, and optionally a key screenshot or a manual failure's key failing lines; freshness compares content, not the revision |
| `bug add/update/search/list/show/report/merge` | Local-first backlog of Markdown bugs with an append-only Log; old IDs still resolve; report candidates are never posted; `merge` is the Git merge driver for bug records |
| `pref`, `consent`, `validate` | Standing preferences versus run-only consent; optional repeated runs |
| `library init/index/merge` | Project librarian, on by default in `knowledge/`: `index.md` and the journal feed, regenerated from their sources; `index --check` fails when they are missing or wrong, and the release task runs the rebuild before the check; `merge` is their Git merge driver |
| `journal add` | Write one short dated post in `knowledge/journal/` that links the records; the move into done and `session close` write one too |
| `timing` | Read-only report of how long stages, tests, bug fixes and human gates took, as elapsed wall-clock time with history ranges that are estimates, not targets |

This table documents 0.9.1. Every command writes records in the format 0.6.0
introduced, which a Chough 0.5.x binary cannot read.

## Cryptographic approvals and commit attestation (`chough attest`)

When an orchestrator hands work to sub-agents, relayed text alone cannot prove what a
human approved. `chough attest` adds an offline Ed25519 capability chain using canonical
58-character Algorand addresses (`REQ-cli-091`, `REQ-records-018`): a human signs a root
approval (`corvid-cap/v1` or `corvid-cap/v2`), orchestrators delegate narrowed scopes to
workers without holding the human's private key, sub-agents verify the chain offline in
milliseconds, and commits carry tamper-checked `refs/notes/attest` signatures plus
deterministic Algorand MainNet anchor notes (`corvid-attest/v1` or `corvid-attest/v2`).
Hybrid `ed25519+ml-dsa-65` keys add post-quantum signatures, and `keygen --encrypt`
protects a key file with a passphrase.

With your `pubkey` in `chough/identity.toml`, closing a gate with `--attest-chain`
records your decision as authenticated instead of relayed. Set `require_signed = true`
there to refuse any close without a signed chain. The attest formats are experimental
and may change before 1.0.

![Delegated human approvals and commit attestation](docs/diagrams/attest.svg)

See [Architecture](docs/architecture.md#authenticated-approvals-and-commit-attestations-chough-attest)
and the [CLI reference](docs/cli.md#authenticated-approvals-and-commit-attestations) for the full command set and key
format.

## Record identities and compatibility

Every new session, evidence entry, bug, inbox entry, journal post and migration
receipt is named `<YYYY-MM-DD>-<slug>`, from its creation date and its title or key,
never by a counter. A same-day clash gets six random hex digits, and the name never
changes. Every ID a record had before 0.6.0, such as `BUG-0012` or an `OBS-` ID, stays
in its `aliases` and still resolves. Cases keep their curated
`TC-<module>-<title-slug>` IDs. Chough 0.5.x cannot read 0.6.0 records, so upgrade
every agent before a project migrates; downgrading is not supported. See the
[CLI reference](docs/cli.md) for the details.

## Parallel work on sessions

Each piece of work is a session folder, `.chough/sessions/<date>-<slug>/`, so branches
that work on different sessions merge with no conflict and need no merge driver. A
session's Timeline is append-only, and a finished session becomes one story in
`.chough/archive/sessions/` that is never moved or trimmed. One agent owns a session's live writes; subagents
report through `chough inbox add`, and starting or switching work never touches
another session. See [Sessions](docs/cli.md#sessions).

## Tested platforms

Chough supports macOS and Linux. Windows is supported through WSL 2 with Ubuntu;
native Windows is not supported, matching SpecSync, which publishes no Windows binary
from 6.0.

| Where | What runs |
|---|---|
| Hosted CI: Ubuntu, macOS | `cargo test` and a release build |
| Hosted CI: Ubuntu, Rust 1.88.0 | `cargo test` with the minimum Rust version |
| Hosted CI: Ubuntu | An `Archive` gate that fails while a SpecSync change is open or a Chough session is unfinished, and holds back only the native archive check; the Fledge `verify` lane (tool versions against the CI pins, format, lint, tests, HI and SpecSync checks, change audit, case definitions, the leak scan, the chough-first skill check, the feature and bug exercise, build); the native archive check and its fixtures |
| Local: macOS arm64 | Development, the exercises and lifecycle records |

On Windows, install Rust, Chough, HI, SpecSync and Fledge inside Ubuntu on WSL 2, and
clone and work on its Linux file system (for example under `~`) with Ubuntu's Git.
That is a Linux system: the hosted Ubuntu jobs build and test the same
`x86_64-unknown-linux-gnu` target, and the `verify` lane there runs the feature and bug
exercise. No job runs inside WSL, so WSL 1, a checkout on a Windows drive such as
`/mnt/c`, Git for Windows and Windows on Arm are not covered. See
[Platforms](docs/integrations.md#platforms).

One 2026-11-01 Kimi Code CLI 0.41.0 run on macOS arm64 auto-discovered the `.agents`
skill, built successfully and attempted a cold resume. It could not safely resume the
archived work because `next` and `status` repeated stale review and ship guidance,
recorded as BUG-0024; it also exposed BUG-0021's missing mapping guidance. The earlier
native-routing fix for BUG-0024 was superseded during merge by main's newer REQ-cli-021
new-cycle behavior. BUG-0025 records the distinct integration defect and is verified by
the later linked TC-cli-0105 pass under the approved alignment change. TC-cli-0105
covers the new-cycle regression and TC-cli-0106 retrospectively reviews the
documentation. Their evidence is not a fresh
post-fix Kimi rerun. Other platforms may work but have not been exercised.

## Known limitations

- Native Windows is not supported (use WSL 2 with Ubuntu). The Windows-specific code
  that remains, such as stopping a command's process tree with `taskkill`, is no
  longer built or tested by CI.
- Calls to Git (fingerprints and revisions) are not yet bounded in time or output.
- SpecSync 6.1.1 and earlier do not flag an approved delta edited after approval;
  SpecSync 6.1.2 does
  ([CorvidLabs/spec-sync#823](https://github.com/CorvidLabs/spec-sync/pull/823)), and
  Chough's own guard still refuses such a delta with older versions.
- In a repository with no commits yet, `chough status` reports the raw `git rev-parse
  HEAD` error as its snapshot; make a first commit before relying on freshness.
- Cursor, Gemini and Grok have not had real discovery or cold-start exercises. Kimi
  remains limited to the single run above, with no fresh post-fix run. Google
  Antigravity has only the unverified narrative report from closed PR #20, recorded
  in the [cold-start exercise](docs/exercises/cold-start.md).

See [integrations and limits](docs/integrations.md) for the rest.

## Try it

- [Feature and bug exercise](docs/exercises/feature-bug-loop.md):
  `fledge run exercise` runs a real loop in a disposable sample.
- [Visual design exercise](docs/exercises/visual-design.md) with rendered review.
- [Cold start by an independent agent](docs/exercises/cold-start.md).
- [Walkthrough](docs/walkthrough.md): install, one feature and bug, and resuming.
- [Your first change](docs/first-change.md): the end-to-end sequence from `git init` to ship, with the refusals it hits.
- [The delta cheatsheet](docs/delta-cheatsheet.md): the copy-paste delta skeleton and its shape rules.
- [Troubleshooting a first run](docs/troubleshooting-first-run.md): refusal, cause and fix.

## Develop Chough

```sh
fledge run fmt
fledge run test
fledge run lint
fledge lanes run verify
```

Read [AGENTS.md](AGENTS.md), [intent](INTENT.md), the [FRD](docs/FRD.md) and the
[CLI contract](specs/cli/cli.spec.md) before changing behavior. Product changes go
through the native SpecSync lifecycle; the policy requires a change for meaningful
files.

- [Architecture](docs/architecture.md), [lifecycle](docs/lifecycle.md), [CLI reference](docs/cli.md)
- [Decisions](docs/DECISIONS.md) and [integrations and limits](docs/integrations.md)
- [Roadmap](docs/roadmap-1.0.md), with delivered work, and [the 1.0 test plan](docs/test-plan-1.0.md)
- [Diagram rendering and visual verification](docs/verification.md)
- [Release steps](docs/releasing.md) and the [change log](CHANGELOG.md)

MIT licensed. This repository's visibility and its software license are separate facts.
