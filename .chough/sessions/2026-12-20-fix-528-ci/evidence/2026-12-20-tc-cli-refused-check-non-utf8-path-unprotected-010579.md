---
kind: evidence
id: 2026-12-20-tc-cli-refused-check-non-utf8-path-unprotected-010579
aliases: []
claim: "TC-cli-refused-check-non-utf8-path-unprotected is Linux-only and cannot prove itself on this Mac: its bound test is #[cfg(target_os = \"linux\")] and macOS rejects non-UTF-8 filenames at open() (Errno 92), so cargo test collects 0 tests here. The earlier 'local' run of the case recorded failed solely because the expected output fragments were absent - the test did not fail, it did not run. The fix is verified locally by the full cargo test suite, the revived note unit tests (TC-cli-restore-note-wording passed) and fledge run linux-verify on the committed HEAD, which runs the Linux test inside chough-linux:3; the case itself belongs to local-linux-aarch64 or ci-linux."
result: not-run
evidence_kind: product-test
case: [TC-cli-refused-check-non-utf8-path-unprotected]
case_digest: [bf177c56cd1bc541f45eb058587986ebb1b336ac88207e2e8b3295badc7ac0fc]
revision: c8a94b3527b3c6e89dc73ee2551d723052999b51
content: e636bb80084c08759b75483d56741100fa53d2bd85f7be2dac15dc4aa4134c16
environment: local
criteria: [FLOW-14]
requirements: []
contracts: []
limitations:
  - a not-run context record, not behavioral proof; the Linux proof is the linux-verify cargo test run on the committed HEAD
observed: 2026-12-20T03:42:25Z
actor:
  - terminal: t29c
---
**TC-cli-refused-check-non-utf8-path-unprotected is Linux-only and cannot prove itself on this Mac: its bound test is #[cfg(target_os = "linux")] and macOS rejects non-UTF-8 filenames at open() (Errno 92), so cargo test collects 0 tests here. The earlier 'local' run of the case recorded failed solely because the expected output fragments were absent - the test did not fail, it did not run. The fix is verified locally by the full cargo test suite, the revived note unit tests (TC-cli-restore-note-wording passed) and fledge run linux-verify on the committed HEAD, which runs the Linux test inside chough-linux:3; the case itself belongs to local-linux-aarch64 or ci-linux.**

Recorded as not-run in local at revision c8a94b3527b3, observed 2026-12-20T03:42:25Z.
