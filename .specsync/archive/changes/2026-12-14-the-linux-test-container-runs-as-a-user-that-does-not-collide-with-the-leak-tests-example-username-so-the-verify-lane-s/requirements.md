---
change: the-linux-test-container-runs-as-a-user-that-does-not-collide-with-the-leak-tests-example-username-so-the-verify-lane-s
artifact: requirements
---

# Requirements

REQ-cli-058 is modified in a single bullet: the `chough-linux:2` image adds a uid-501 user named
`choughci` instead of `dev`. The rename keeps uid 501 (the first account uid on macOS, so
bind-mounted files stay owned by the checkout's user) and picks a username that does not collide
with the example usernames the leak tests use, so the verify lane's leak check no longer flags this
repository's own case files. The image set (`chough-linux:1/2/3`), the toolchain pins and the
version-check behaviour are unchanged.

The false rationale ("matching the macOS account that owns the checkout") lives in
`tools/linux/Dockerfile` and `tools/linux/README.md`, not in the spec, and is corrected there.

See `deltas/cli.md`.