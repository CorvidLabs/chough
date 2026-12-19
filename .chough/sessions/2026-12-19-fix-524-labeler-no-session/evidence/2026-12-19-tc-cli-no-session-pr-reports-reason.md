---
kind: evidence
id: 2026-12-19-tc-cli-no-session-pr-reports-reason
aliases: []
claim: "Ran bash -c set -euo pipefail\\nt=\"$(mktemp -d)\"\\ntrap \"rm -rf $t\" EXIT\\ngit -C \"$t\" init -q -b main\\ngit -C \"$t\" -c user.name=fixture -c user.email=none commit -q --allow-empty -m base\\nif out=\"$(tools/chough-label-prs.sh 7 \"$t\" 2>/dev/null)\"; then rc=0; else rc=$?; fi\\nprintf \"%s\\n\" \"$out\"\\nprintf \"exit=%s\\n\" \"$rc\"\\n[[ \"$rc\" == 0 ]]\\n[[ \"$out\" == *\"stage=none (no Chough session in this PR)\"* ]] for TC-cli-no-session-pr-reports-reason: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-no-session-pr-reports-reason]
case_digest: [191b0b71a04660ed5d22d5975d9d12ab798bd7ec586fb37f8c8515d17841a21f]
command:
  - bash
  - "-c"
  - "set -euo pipefail\\nt=\"$(mktemp -d)\"\\ntrap \"rm -rf $t\" EXIT\\ngit -C \"$t\" init -q -b main\\ngit -C \"$t\" -c user.name=fixture -c user.email=none commit -q --allow-empty -m base\\nif out=\"$(tools/chough-label-prs.sh 7 \"$t\" 2>/dev/null)\"; then rc=0; else rc=$?; fi\\nprintf \"%s\\n\" \"$out\"\\nprintf \"exit=%s\\n\" \"$rc\"\\n[[ \"$rc\" == 0 ]]\\n[[ \"$out\" == *\"stage=none (no Chough session in this PR)\"* ]]"
exit_code: 0
duration_seconds: 0
revision: bd291202013958dfefacda86d36947540b4ff947
content: 30796918a3253f97edf88bb43d2cd41c2140413eab9c51f09ccc4143a3ff476b
environment: local-macos-arm64
fingerprint: sha256:e14fd23d00c2e7c37b73e348306fd2fe1cfb0bb6f0124e7e1c21c3e2954a9a5b
criteria: [LIFE-33]
requirements: [REQ-cli-083]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-19T02:09:52Z
actor:
  - terminal: t261
---
**Ran bash -c set -euo pipefail\nt="$(mktemp -d)"\ntrap "rm -rf $t" EXIT\ngit -C "$t" init -q -b main\ngit -C "$t" -c user.name=fixture -c user.email=none commit -q --allow-empty -m base\nif out="$(tools/chough-label-prs.sh 7 "$t" 2>/dev/null)"; then rc=0; else rc=$?; fi\nprintf "%s\n" "$out"\nprintf "exit=%s\n" "$rc"\n[[ "$rc" == 0 ]]\n[[ "$out" == *"stage=none (no Chough session in this PR)"* ]] for TC-cli-no-session-pr-reports-reason: passed (exit 0).**

Recorded as passed in local-macos-arm64 at revision bd2912020139, observed 2026-12-19T02:09:52Z. The raw log stays in the machine-local store.
