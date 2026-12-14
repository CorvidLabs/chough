---
change: the-linux-test-container-runs-as-a-user-that-does-not-collide-with-the-leak-tests-example-username-so-the-verify-lane-s
artifact: context
---

# Context

`fledge run linux-verify` runs the verify lane inside `chough-linux:3`, whose user is `dev`
(uid 501), created by `tools/linux/Dockerfile`. Chough's leak check treats a known username as
something that must not appear in the tree. Inside that container `dev` is a known username, and
the repository's own case files use `dev` as an example username — for example the case title at
`.chough/cases/records.control-and-echo.cases.toml:134`, "With the user named dev, …" — so the
leak check flags those case files. That is a test-environment false positive: it blocked the local
Linux lane at its `leaks` step (step 9). On a real machine the checkout account is `tob`, so `dev`
is not a known username there and nothing is flagged; the product behaviour is correct.

This is not the 2026-11-12 host-name bug
(`.chough/bugs/2026-11-12-the-leak-check-reads-an-ordinary-word-equal-to-a-short-host`, fixed and
verified); that was the `host_anywhere` matcher in `src/leaks.rs`. This is the user-name matcher
(`add_user`, `src/leaks.rs`), a different code path, and it is behaving correctly. The container's
own username collides with the tests' example; the matcher is not at fault.

A second defect travels with the first: the rationale given for the `dev` user — "matching the
macOS account that owns the checkout" (`tools/linux/Dockerfile:23` and `tools/linux/README.md:9`) —
is false. The macOS account that owns the checkout is `tob`; only the uid (501, the first account
uid on macOS, so bind-mounted files stay owned by the checkout's user) matches, not the name.

Decided (0xLeif, from the options presented): rename the container user, keeping uid 501, to a name
that does not collide, rather than change the product's leak matcher or any security-sensitive
matcher. The chosen name `choughci` appears nowhere in the repository. Verified: CI runs natively
on ubuntu-latest and never consumes the Linux image, so the rename is CI-safe and only the local
`fledge run linux-verify` lane is affected; `tests/linux_image.rs` pins the image tags but not the
username, so no test breaks.