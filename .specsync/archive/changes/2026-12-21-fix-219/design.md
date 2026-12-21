---
change: fix-219
artifact: design
---

# Design

One Markdown file, `integrations/coordination.md`, with these sections:

1. What it is: optional, no runtime dependency on hc, Herdr or Rune; Rune is a
   separate Fledge plugin.
2. Roles: one coordinator, which talks to the human, assigns work, relays gate
   decisions with their exact words and merges or asks for merges; workers, one per
   task.
3. One agent, one worktree, one branch, one session, one native change, one pull
   request, with the commands to set that up and pin the session.
4. Starting workers: the five versioned hc templates and `hc run`, or any terminal.
5. Reporting back: `chough inbox add` and `inbox fold`; inbox entries never decide.
6. Human gates: `chough gate list` / `gate record`, `checkpoint --close-gate`.
7. Standalone review commands: `chough change ready`, `status`, `check`, `next`,
   `gate list`, `change ship`, all plain CLI with no runner.
8. The merge rule and standalone merge commands: archive first, green required CI at
   the real tip, one pull request at a time, refresh the others afterward in their own
   worktree; the three Git merge drivers.

`integrations/README.md` gets a section linking it; `docs/integrations.md` links it
beside the hc templates. `tests/integrations.rs` gets one test that the guide exists,
says it is optional with no runtime dependency, names every template, and covers
each required topic by a stable phrase or command; the README test also checks the
link. REQ-cli-065 is modified to require the guide.

Rejected: putting the guide in the skill (the skill must not depend on hc, and
coordination is optional); a new requirement ID (the guide is part of the same
integrations folder REQ-cli-065 already covers).
