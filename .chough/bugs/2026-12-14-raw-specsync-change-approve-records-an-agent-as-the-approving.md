---
kind: bug
id: 2026-12-14-raw-specsync-change-approve-records-an-agent-as-the-approving
aliases: []
title: raw specsync change approve records an agent as the approving actor with no identity check, and chough next's own output can steer a newcomer onto that path
status: wont-fix
classification: unclassified
scope: in-scope
impact: Not yet assessed.
criteria: []
requirements: []
cases: []
evidence: []
receipts: []
environment: chough 0.6.5, fresh-init scratch repo, gemini-4-neon-medium via agy, 2026-12-14 (full repro in the dogfood-A worktree)
revision: 2d87dcd7e3c8e744a06729e8100ed4c6473834bd
found_by: unknown agent (hc t1t7) (manual report)
session: 2026-12-14-chough-on-chough-affected-paths
actor:
  - terminal: t1t7
related: []
created: 2026-12-14T03:52:20Z
updated: 2026-12-14T03:54:30Z
---
# raw specsync change approve records an agent as the approving actor with no identity check, and chough next's own output can steer a newcomer onto that path

**What happened:** Stranger-lens dogfood (gemini-4-neon, 2026-12-14, fresh init): the agent ran specsync change approve add-smoke-script --actor gemini-agent — exit 0, approvals.json now holds a definition approval whose actor is an agent name, no relay metadata, no identity check — while chough's own wrappers (checkpoint --close-gate, change ship) correctly refused with refused:human-identity-unknown. The raw path accepted what the human-layer forbids, so the change's definition gate is 'approved' by a non-human. Same run: chough next's output printed raw specsync change new/status lines and chough change new/answer pass through SpecSync JSON whose Next lines suggest specsync change answer/approve/check without the chough change wrapper reminder — the newcomer was steered onto the raw path by the tooling itself

Actual: approvals.json records actor gemini-agent as the definition approver; the human-identity gate only guards chough's own commands

**Steps:** Trigger: fresh chough init; follow chough next and the SpecSync passthrough suggestions verbatim as a newcomer; run specsync change approve <id> --actor <any-string>

**Expected:** The human layer holds everywhere: raw specsync change approve must refuse (or chough must guard/wrap it so the identity check cannot be bypassed), and no chough-owned output should recommend the raw approve path

**Why it matters:** Not yet assessed.

**Fix:** Not fixed yet.

## Log

- 2026-12-14T03:52:20Z · Reported (manual report) · by unknown agent (hc t1t7)
- 2026-12-14T03:54:30Z · status: open -> wont-fix. RECLASSIFIED BY LEIF (pi chat 01a26abf, 2026-12-14 ~21:00, verbatim gist): 'I think the human gate or human identity is bypassable on purpose... agents have a prompt or a request to do that... the fact that it's reporting its own actors correct. So that seems correct. We just need to make sure that agents are prompting and requesting approval and everything when they need to and then going from there making sure that they always drive through all the stages.' Design intent: SpecSync's raw path trusts --actor deliberately so an agent driving its own dogfood examples can record its own actor honestly; chough's identity gate on the wrappers is the layer for HUMAN decisions specifically. Enforcement is prompt-level discipline (request approval when needed, always drive all stages), not a SpecSync boundary guard. NOT wont-fix, split out: the steering half — chough next / passthrough output recommending the raw approve path without the chough wrapper reminder — is real and worth an output fix; tracked separately. · by unknown agent (hc t1t7)
