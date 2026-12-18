# Context

When working in a fresh git worktree or checkout on a feature branch where `.chough/local/active-session` is unset and multiple open sessions exist (for example, an open session from the default branch plus this branch's own open session), `chough next` and other session-resolving commands currently refuse because there is no local pointer.

Requested from `CorvidLabs/jackdaw#368`: add branch-aware session pickup so that when `--session` / `CHOUGH_SESSION` is omitted and `.chough/local/active-session` is absent, Chough checks which open unfinished sessions were touched on the current non-default git branch (`merge-base..HEAD` plus uncommitted tracked/untracked working-tree paths under `.chough/sessions/`) and selects the match automatically when exactly one open unfinished session matches.
