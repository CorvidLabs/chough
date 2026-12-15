---
change: stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements
artifact: context
---

# Context

From the dogfood program (gemini stranger-lens run A, verified in
.chough/bugs/2026-12-14-stage-advance-test-accept-succeeds-with-zero-test-evidence.md):
chough stage advance test->accept succeeds with zero test evidence immediately after
chough next says recorded test evidence is needed before accept. The advertised gate is
not the enforced gate — exactly the class of gap this program exists to close.

Constraints: the advance path must not change for sessions that DO hold covering
evidence; the refusal follows the established refused:* shape with a fix line naming the
evidence path (chough cases run / chough evidence add); HI criterion CHECK-3.
