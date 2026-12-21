# Integrations

This folder is optional. It holds example templates for hc, Herdr's terminal runner,
for running Chough agents as hc terminals, so a person can watch and steer them from
another screen. Chough has no runtime dependency on hc, Herdr or Rune: nothing in
`src/` or the shipped skill starts or calls them, and Chough works the same in any
terminal. Rune is a separate Fledge plugin, not Chough behavior (LIFE-24).

## Templates

| Host | Template | Command | `chough init --host` | Status |
|---|---|---|---|---|
| Claude Code | [claude-code/hc-template.md](claude-code/hc-template.md) | `claude` | `claude` | supported |
| Codex | [codex/hc-template.md](codex/hc-template.md) | `codex --no-daemon` | `openai` | supported |
| Kimi Code | [kimi/hc-template.md](kimi/hc-template.md) | `kimi` | `openai` | supported |
| Grok | [grok/hc-template.md](grok/hc-template.md) | `grok` | `openai` | supported |
| Local agent | [local/hc-template.md](local/hc-template.md) | `chough-local-agent` (a placeholder) | `openai` | supported |

Every template tells the agent to read the project's `AGENTS.md`, load the
chough-workflow skill, resume with `chough next --environment local`, stop at the human
gates and report back with `hc send`. They differ only in the command and the `--host`
value. The `--host` values follow [the host table](../docs/integrations.md#hosts):
Codex, Kimi, Grok and the local agent use the shared `.agents/skills` copy (`openai`),
which a project set up for any of them already has. Each template's skill file is the
one its own `chough init` creates. Claude Code's
template also says to open the skill file directly, since Claude Code does not
discover `.agents/skills` on its own. Codex runs with `--no-daemon`, as hc requires.

The local template's command is a placeholder. Replace it with your local agent's
invocation. Local agents are a supported host since #220 qualified them, after a month
of local models running Chough in daily work.

## Coordinating several agents

[coordination.md](coordination.md) is the multi-agent coordination guide: the
coordinator's role, one worktree, branch and session per agent, reporting with
`chough inbox add`, human gates, review commands that run without hc, and the merge
rule with the merge drivers. It pairs with the templates above, which start the
workers.

## GitHub stage labels

[github/README.md](github/README.md) is a separate optional template (LIFE-31).
Copying it into a project is what turns on pull request labels for the seven
main Chough stages. Chough does not call GitHub, and `chough init` does not
install the workflow.

## Using a template

hc reads templates from its own templates folder. Copy one there under its `name`, for
example `chough-codex.md`. Then start an agent on a scoped task:

```sh
hc run --bg --name <lane> --cwd <worktree> chough-codex "<task>"
```

The front matter keeps exactly the three keys hc documents: `name`, `description`
and `command`. The body is the agent's instructions, and hc adds your task after it.

## Versions

[templates.toml](templates.toml) lists each template with its `chough init --host`
value, its status and an ordered list of its versions, each with the SHA-256 of the file
at that version. When you change a template, append the next version with the new
digest, and never edit a listed entry. `tests/integrations.rs` fails while a template's
newest listed digest is not its file's digest, while its versions don't run 1, 2, 3 in
order, or while a digest repeats. A changed template therefore needs the next version
appended. The tests can't tell whether a listed entry was edited in place, so that
edit is for review to catch in the diff.

## Host-matrix runs

The 1.0 host-matrix harness (#218) keeps one `adapter.sh` beside each template. It
reads the adapter, and the template only for the optional hc driver. A harness result
is recorded against the host, not against hc.
