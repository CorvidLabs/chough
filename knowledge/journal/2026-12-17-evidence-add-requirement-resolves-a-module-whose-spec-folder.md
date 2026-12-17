---
id: 2026-12-17-evidence-add-requirement-resolves-a-module-whose-spec-folder
title: evidence add --requirement resolves a module whose spec folder…
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-17
time: 2026-12-17T01:17:14Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-17-fix-397.md
  - .specsync/archive/changes/2026-12-17-fix-397/
record: .chough/archive/sessions/2026-12-17-fix-397.md
actor:
  - agent: claude-code
---
# evidence add --requirement resolves a module whose spec folder…

evidence add --requirement resolves a module whose spec folder spells - as _ (REQ-cli-005, #397)

Why: Kyntrin decided "Approve scope of fix-397: evidence add resolves REQ-<module>-<n> to a specs/ folder spelling - as _ (src/evidence.rs, tests/cli.rs, docs/cli.md, REQ-cli-005 delta, changelog fragment, case file)": "Approve fix-397 scope." (Orch session chat (Claude Desktop), relayed by Orch, 2026-12-16); recorded by claude-code-chough; a relayed claim, not authenticated; ran specsync change approve fix-397 as Kyntrin

Verified: Ran cargo test --locked --test cli -- --exact evidence_add_resolves_a_module_folder_spelled_with_underscores for TC-cli-evidence-underscore-module: passed (exit 0). - 7130f22d2be5; limits: outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected; inherited environment variables were not recorded

Read more: [the story](../../.chough/archive/sessions/2026-12-17-fix-397.md) · [the archived change](../../.specsync/archive/changes/2026-12-17-fix-397/)
