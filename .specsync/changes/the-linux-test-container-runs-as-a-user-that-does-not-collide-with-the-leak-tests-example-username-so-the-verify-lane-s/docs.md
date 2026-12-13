---
change: the-linux-test-container-runs-as-a-user-that-does-not-collide-with-the-leak-tests-example-username-so-the-verify-lane-s
artifact: docs
---

# Docs

No user-facing documentation change. The renamed user is internal to the Linux test image under
`tools/linux/` (Dockerfile, image.sh, and that directory's own README); chough's CLI surface,
`docs/` and user-facing behaviour are unchanged. No changelog fragment is added for this
test-infrastructure fix, following the precedent of the internal leak-guard change.