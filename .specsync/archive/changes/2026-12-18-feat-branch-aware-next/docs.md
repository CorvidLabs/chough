# Docs

User-facing behavior is documented in `changelog.d/2026-12-18-feat-branch-aware-next.md`. No CLI flags or public schemas change; `chough next` adds an optional `session_branch` field and `Session:` line only when a session is resolved from the current branch without a local pointer.
