# Your first change

A walkthrough of one change end to end in a repository that has no specs, no
chough records and no HI files yet: init, capture the intent, scaffold the
module spec, open the session, create and approve the native change,
implement, verify, ship. The sequence is the one a first-run dogfood walked on
chough 0.6.7, specsync 6.4.3 and hi 0.8.0, and every refusal named below is
one the tools actually print; [the troubleshooting table](troubleshooting-first-run.md)
collects them.

The division of labour is the one the [README](../README.md) describes: HI keeps
the human's wording, SpecSync owns the contracts and the change lifecycle,
Chough keeps the checkpoint that lets any agent resume, and the human decides
the intent, the scope and the review. Throughout, `<module>` is the spec
module the change touches — a lowercase name like `demo` — and `<slug>` is the
session key.

## 1. Init the repository

```sh
git init
chough init
```

`chough init` installs the workflow skill, writes `.chough/`, sets the two
chough merge drivers, and does not open a session. With `--objective
"<outcome>"` it opens the first session instead, and step 3 is then already
done. It does not create `.specsync/` or `hi/`; steps 2 and 4 do.

## 2. Scaffold the module spec first

```sh
specsync init                # .specsync/config.toml and sdd.json
specsync add-spec <module>   # specs/<module>/: spec, context, requirements, tasks, testing
```

`specsync scaffold <module>` is the auto-detecting variant: it matches source
files for the module and registers it. Either way, fill the spec's `files:`
list in `specs/<module>/<module>.spec.md` with the module's source paths
before going on:

```yaml
files:
  - src/main.py
```

> **Order matters.** The ownership check at approval time refuses any affected
> path no spec owns — "no declared module canonically owns this affected
> path" — and it refuses at approval, not when you create the change, so the
> wall comes late. A change created before any spec exists, or declaring a
> path the spec's `files:` list does not cover, hits it. `specsync check` also
> fails on an empty `files:` list.

## 3. Open the session

```sh
chough session new <slug> --objective "<the outcome, in the human's words>"
chough session use <slug>
```

The session folder `.chough/sessions/<date>-<slug>/` is the checkpoint: its
`session.md` front matter is what any agent resumes from. Each pull request or
line of work gets its own session, so parallel branches never write the same
checkpoint.

## 4. Capture the intent in HI

```sh
hi <MODULE>-1 "<the observable outcome, in the human's words>"
hi <MODULE>-2 "<another outcome>"
hi check
chough checkpoint --criterion <MODULE>-1    # repeat the flag per criterion
```

Capture is hi's default action, and it bootstraps `hi/` and `INTENT.md` when
they do not exist. Criterion IDs never move. `chough checkpoint --criterion`
binds each criterion to the session so `chough next` can see what the work
covers.

## 5. Create the native change

```sh
chough change new "<plain-language description>" --spec <module> --path <path> --path <path>
```

`chough change new` runs `specsync change new` and passes SpecSync's output,
refusals and exit code through unchanged. The change ID is the description
slugified — "add a greeting" becomes `add-a-greeting`. Declare every affected
path, including tests; the ownership check (step 2) judges those paths.

## 6. Answer the deterministic interview

`change new` prints the questions it wants answered. A typical change is asked
exactly three:

```sh
chough change answer <id> acceptance_criteria "<the observable outcome that proves it>"
chough change answer <id> public_contract no      # yes or no
chough change answer <id> architecture_risk no    # yes or no
```

`chough change answer` runs `specsync change answer` and passes it through.

## 7. Write the delta and complete every artifact

The delta says what the change does to the module's contract. One file per
affected spec, named exactly the module name, at
`.specsync/changes/<id>/deltas/<module>.md`. The [delta cheatsheet](delta-cheatsheet.md)
has the copy-paste skeleton and the shape rules; the short form:

```markdown
# Delta: <module>

## Added

### REQUIREMENT REQ-<module>-1

The <thing> SHALL <normative statement>.

#### Acceptance Criteria

- observable, checkable outcome
```

Then complete every selected artifact in `.specsync/changes/<id>/`:
`plan.md`, `tasks.md`, `testing.md`, `docs.md`, `context.md`,
`requirements.md`, and `design.md` when it was selected. Every one of them
still holds scaffold placeholders, and approval refuses while any does —
"artifact is incomplete: <path>". Two artifacts need more than real text:
`plan.md` must fill its Approach, Out of scope, Steps, Risks and Constraints
consulted sections, and `testing.md` must carry a `## Requirement evidence`
table with a row per requirement the change adds — `check` refuses without
it.

`chough change ready <id>` is the approval dry run: it lists everything still
missing, names each fix and writes nothing. Run it until it says "Nothing is
missing."

## 8. Approve — a human decision, relayed

```sh
chough change approve <id> --actor <human> \
  --words "<their exact words>" \
  --where "<where and when they said them, e.g. pi chat <session>, message 3, 2026-12-18>" \
  --recorded-by <agent>
```

The approval records a human's decision. An agent relays it: `--words` are the
human's exact words, `--where` cites where they said them so the citation
resolves, and `--recorded-by` names the agent doing the relaying (`chough
<version>` when omitted). Never record words a human did not type.

If `<human>` is not a configured human, chough refuses —
`refused:human-identity-unknown` — and prints the shape of the identity file.
Add them to `.chough/local/identity.toml` for this checkout (or the user file
under `$XDG_CONFIG_HOME/chough/`):

```toml
[[human]]
name = "<display name>"
aliases = ["<the name as typed>"]
specsync_actor = "<their SpecSync actor>"
```

## 9. Implement, verify, record evidence

Implement against the approved definition, then run the repository's checks.
Record what was actually checked with chough's evidence:

```sh
chough change check <id> --no-commit    # materialize the delta; the requirement IDs now exist
chough evidence add --criterion <MODULE>-1 --requirement REQ-<module>-1 \
  --kind product-test --outcome passed \
  --environment "<host, e.g. macOS arm64>" \
  --summary "<what ran and what it showed>"
```

Requirement IDs do not materialize until the first `check` runs:
`chough evidence add --requirement` before that refuses — "requirement
REQ-… not found … a requirement an approved native change adds that is not yet
materialized: run chough change check <change> --no-commit …" — which names
the fix. `--criterion`, `--kind`, `--outcome`, `--environment` and `--summary`
are all required; `--requirement` is the optional link to the change's
requirement.

## 10. Check, review, ship — no commits in between

> **Order matters.** `check --commit` is the last step that commits: a commit
> after it stales the evidence, and ship then refuses — "verification evidence
> is stale for the current tree". Run check, review and ship back to back with
> nothing committed between them.

```sh
specsync change check <id> --commit      # or: chough change check <id> — the same thing
specsync change review <id> --reviewer <ascii-name>
specsync change ship <id>
chough stage advance --to done --reason "<why the work is done>"
```

- `check --commit` materializes the approved delta into `specs/<module>/`,
  verifies, and commits the spec and the verification evidence. It also
  refuses incomplete tasks ("tasks.md contains incomplete tasks … mark each
  one `[x]`").
- `review` records a scoped human review. `--reviewer` is required and must be
  a stable ASCII name — "scoped reviewer claim contains unsupported
  characters" otherwise. The reviewer is a recorded claim, not an
  authenticated identity.
- `ship` finalizes and archives the change. Only one change archives at a
  time: with another still open, ship refuses — "Archive `<other>` first".
- `chough change ship` folds check, ship, closing the review gate and moving
  the session to done into one command; the sequence above is the same path
  step by step, for when you want to see each piece.
- `stage advance --to done` makes the session a story under
  `.chough/archive/sessions/`. Commit it, then run `chough doctor --fix
  --session <id>` to remove the committed session folder, and commit that.

When a refusal stops you, [the troubleshooting table](troubleshooting-first-run.md)
names the cause and the fix.
