---
change: the-linux-test-container-runs-as-a-user-that-does-not-collide-with-the-leak-tests-example-username-so-the-verify-lane-s
artifact: tasks
---

# Tasks

- [x] `tools/linux/Dockerfile`: rename the `dev` user and build stage to `choughci` (the `AS dev` stage, the `useradd`/`chown`, and both `USER dev` lines), keeping uid 501.
- [x] `tools/linux/Dockerfile`: correct the `chough-linux:2` rationale comment — uid 501 is the first account uid on macOS so bind-mounted files stay owned by the checkout's user, and the username is `choughci` so the leak check does not flag this repository's own case files.
- [x] `tools/linux/image.sh`: build the renamed stage (`--target dev` becomes `--target choughci`).
- [x] `tools/linux/README.md`: update the `chough-linux:2` row with the renamed user and the corrected rationale.
- [ ] Rebuild the image (`fledge run linux-image`) and run `fledge run linux-verify`; confirm the `leaks` step passes with no `user-name` finding.
- [x] Confirm no `dev` user reference remains in `tools/linux/` (stage name, `USER`, `useradd`, `chown`, `--target`); only the `2>/dev/null` redirects remain.

The REQ-cli-058 delta materializes into `specs/cli/requirements.md` when `chough change check`
finalizes the change, so it is not a manual task here. Scope approval by 0xLeif, the
implementation review, CI, the push and the merge are human-gated and happen after verification;
per the 2026-10-31 lesson they are plain text, not checkboxes.