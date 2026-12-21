---
kind: evidence
id: 2026-12-20-whole-directory-archive-move-demonstrated-by-tests-sessions-rs
aliases: []
claim: Whole-directory archive move demonstrated by tests/sessions.rs an_archive_of_a_session_with_evidence_keeps_every_file_under_archive_sessions_id and the_archive_step_records_itself_in_its_own_commit_or_pending_marker, both green via chough cases run; every file under the session dir lands byte-for-byte under .chough/archive/sessions/<id>/ and the flat story file is still written alongside, preserving the KNOW-30 archive path.
result: passed
evidence_kind: structural
revision: 2b746f091e843d8826fe4eb51bb007b5199915b0
content: 9ab5f811c21643bebb4f8907c44de0874d77679c1623e2ac7f29217169975b58
environment: local-macos-arm64
criteria: [KNOW-30]
requirements: [REQ-history-017]
contracts: [specs/history/history.spec.md]
limitations: []
observed: 2026-12-20T07:03:25Z
actor:
  - terminal: t2bb
---
**Whole-directory archive move demonstrated by tests/sessions.rs an_archive_of_a_session_with_evidence_keeps_every_file_under_archive_sessions_id and the_archive_step_records_itself_in_its_own_commit_or_pending_marker, both green via chough cases run; every file under the session dir lands byte-for-byte under .chough/archive/sessions/<id>/ and the flat story file is still written alongside, preserving the KNOW-30 archive path.**

Recorded as passed in local-macos-arm64 at revision 2b746f091e84, observed 2026-12-20T07:03:25Z.
