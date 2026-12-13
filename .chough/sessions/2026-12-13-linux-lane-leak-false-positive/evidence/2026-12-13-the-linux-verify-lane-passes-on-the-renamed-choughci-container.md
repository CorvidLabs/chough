---
kind: evidence
id: 2026-12-13-the-linux-verify-lane-passes-on-the-renamed-choughci-container
aliases: []
claim: "The Linux verify lane passes on the renamed choughci container user: all 12 steps green and the leaks step returned findings:[] where it previously reported a user-name finding on the repository's own case files. Confirms the dev-to-choughci rename fixes the false positive with no product or leak-matcher change."
result: passed
evidence_kind: product-test
method: fledge run linux-verify (fledge lanes run verify inside chough-linux:3, arm64)
revision: 76d25e19b5185493562e71805ccfbf15c9da001a
content: e2b8aa09fc8fa53d4b49f163e9a5ba925c813ec9a1b25545407559f9bbe19815
environment: local-linux-aarch64
criteria: [DRIVE-22]
requirements: [REQ-cli-058]
contracts: []
limitations:
  - "recorded on a toolchain that differs from CI: differs: SpecSync 6.4.1 (CI 6.4.0); Fledge 1.8.1 (CI 1.8.0)\n2026-11-24T00:27:07Z\nHI: installed 0.8.0, CI pins 0.8.0\nSpecSync: installed 6.4.1, CI pins 6.4.0\nFledge: installed 1.8.1, CI pins 1.8.0\nRust"
observed: 2026-12-13T23:57:30Z
actor:
  - terminal: t1vk
---
**The Linux verify lane passes on the renamed choughci container user: all 12 steps green and the leaks step returned findings:[] where it previously reported a user-name finding on the repository's own case files. Confirms the dev-to-choughci rename fixes the false positive with no product or leak-matcher change.**

Recorded as passed in local-linux-aarch64 at revision 76d25e19b518, observed 2026-12-13T23:57:30Z.
