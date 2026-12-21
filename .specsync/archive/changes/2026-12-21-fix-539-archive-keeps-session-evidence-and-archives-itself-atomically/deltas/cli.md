---
spec: cli
---

# Delta: cli

## Added

### REQUIREMENT REQ-cli-089

The doctor surfaces keep archive integrity visible. `chough doctor --fix` SHALL print one line per path it moves or deletes before performing that move or deletion, and `chough doctor --leaks` SHALL flag every file left unreferenced under `.chough/sessions/` by a past archive (a path that belongs to no open session and is not carried by its session's archive), naming each path and the session it belonged to. `chough next` SHALL route a tree with a pending archive move to reviewing that move — naming the marker or the moved paths and the review action — before any deletion happens, and SHALL NOT instruct deletion while the move is pending. Every refusal SHALL save nothing and name the blocking paths.

#### Acceptance Criteria

- `chough doctor --fix` lists each moved or deleted path, one line each, before acting on it.
- `chough doctor --leaks` names files a past archive left unreferenced under `.chough/sessions/`, with their session.
- `chough next` on a pending archive move names the move and the review action and never instructs deletion.
- Refusals save nothing and name the blocking paths.
