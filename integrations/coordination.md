# Coordinating several agents

This guide is optional. It says how one person and several agents share a Chough
project: who coordinates, where each agent works, how work is reviewed and when it
merges. Chough has no runtime dependency on hc, Herdr or Rune. Every command below is
a plain `chough`, `specsync`, `git` or `gh` command that runs in any terminal; hc only
starts the agents and carries their messages. Rune is a separate Fledge plugin, not
Chough behavior (LIFE-24).

The rules here are the ones in `AGENTS.md` and the workflow skill
(`.agents/skills/chough-workflow/`), gathered in one place. Where they differ, the
skill wins.

## The coordinator

One agent, or the person, is the coordinator. It:

- talks to the human, and is the only agent that relays a human decision;
- splits the work into tasks of one issue each and gives each task to one worker;
- reads the workers' reports and answers their questions;
- reviews each worker's pull request, and merges it or asks the human to merge it,
  following [the merge rule](#the-merge-rule).

The coordinator does not edit a worker's files, its session or its branch. A worker
does its one task, stops at the human gates and reports. Neither invents a human
decision: a gate closes only with words a human gave, quoted exactly, or on an
authority the human gave in advance, recorded in the agent's own name
(`<agent>-<terminal>`).

## One agent, one worktree

Each worker has its own worktree, its own branch, its own Chough session and its own
native change, and opens its own pull request:

```sh
git worktree add -b fix-<issue> ../<project>-<issue> origin/main
cd ../<project>-<issue>
chough session new fix-<issue>
export CHOUGH_SESSION=<the session id it printed>
chough next --environment local
```

- Pin the session with `CHOUGH_SESSION`, or pass `--session <id>` to every command
  when the shell keeps no variables, so the worker's records land in its own session
  whatever the shared pointer says.
- Never edit another pull request's session. Each session is its own folder, so two
  branches merge without a checkpoint conflict.
- Never run a Git command that rewrites the worktree (`pull`, `merge`, `rebase`,
  `checkout`, `switch`, `stash`, `restore`, `reset --hard`, `cherry-pick`) in a
  worktree where another agent may be running a Chough command (#387).
- A fork inside one change uses separate clones, not worktrees; see the Fork section
  of the skill's `references/plan.md`.

## Starting workers

The five versioned templates in this folder start a worker under hc:

| Host | Template |
|---|---|
| Claude Code | [claude-code/hc-template.md](claude-code/hc-template.md) |
| Codex | [codex/hc-template.md](codex/hc-template.md) |
| Kimi Code | [kimi/hc-template.md](kimi/hc-template.md) |
| Grok | [grok/hc-template.md](grok/hc-template.md) |
| Local agent | [local/hc-template.md](local/hc-template.md) |

Each one tells the worker to read `AGENTS.md`, load the skill, pin its own session,
resume with `chough next --environment local`, stop at the human gates and report
with `hc send`. Start one in the worker's worktree:

```sh
hc run --bg --name <lane> --cwd <worktree> chough-codex "<task>"
```

Put the issue, the session key and the coordinator's address in the task. Without
hc, paste the template's body and the task into any agent session in that worktree.
[templates.toml](templates.toml) records each template's versions; see the
[README](README.md#versions).

## Reporting back

A worker that is not the session's owner never edits that session. It reports into
it with an inbox entry:

```sh
chough inbox add --session <key> --from <name> \
  --kind observation|decision|completed|question --text "<text>"
```

A worker in a separate clone adds `--root <coordinator's clone>`. The owner runs
`chough inbox list` and `chough inbox fold`; `chough next` names unfolded entries.
An inbox entry never approves, reviews, consents, closes a gate or moves a stage.
Under hc, `hc send` carries the message; the inbox keeps the record.

## Human gates

There are three: intent, scope and implementation review. A worker opens one with
`chough checkpoint --awaiting-human "<decision>"` and keeps doing authorized work.
The coordinator shows the human every open gate with its summary and digest:

```sh
chough gate list
```

and records the human's one reply for the listed gates only:

```sh
chough gate record <list> --gates 1,2 --decided-by "<who>" --words "<their words>" \
  --where "<where and when, relayed by whom>" --recorded-by "<agent>-<terminal>"
```

## Review commands

Review needs no runner. In the worker's worktree, or a fresh checkout of its branch:

```sh
chough change ready <id>          # what is still missing before approval; writes nothing
chough change status <id>         # SpecSync's native state of the change
chough next --environment local   # the next action, gates and stale evidence
chough cases run --environment <env> <case>
chough change check <id>          # structural verification, committed
fledge lanes run verify           # the project's own checks
```

Then read the change package, the diff, the delta and the evidence. When the human
accepts, the worker ships the change at the review gate:

```sh
chough change ship <id> --close-gate "Implementation review of <id>" \
  --decided-by "<who>" --words "<their words>" --where "<where>" \
  --recorded-by "<agent>-<terminal>"
```

A block or a request for changes closes the gate with `--verdict block` or
`--no-native` instead, and the work goes back to build.

## The merge rule

Merge a pull request only when:

1. every native change on it is shipped and archived, its session story is committed,
   and `chough doctor --fix` has removed the committed session folder in a second
   commit;
2. every required check passes at the pull request's real tip, including the
   SpecSync Archive check, which stays red while a change is open;
3. the human, or the coordinator on the human's standing authority, decides to merge.

Merge one pull request at a time:

```sh
gh pr checks <number> --watch
gh pr merge <number> --squash
```

After each merge, every other open pull request brings in the new `origin/main` in
its own worktree, by its own agent, then reruns `fledge lanes run verify` and
`chough change check <id>` before it asks for review again. A stacked branch moves
onto `origin/main` once its base is merged.

Set Chough's two merge drivers and SpecSync's once per clone, so records merge
without hand edits:

```sh
git config --local merge.chough-bug.driver "chough bug merge %O %A %B"
git config --local merge.chough-generated.driver "chough library merge %O %A %B"
git config --local merge.specsync.driver "specsync merge-file %O %A %B %P"
```

`requirements.md` can still conflict (CorvidLabs/spec-sync#862): keep both sides'
requirements, with unique IDs. Two branches that changed the same session keep both
Timelines' entries and one coherent checkpoint, never an invented decision.
