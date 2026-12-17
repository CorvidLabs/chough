---
change: fix-close-hygiene
artifact: context
---

# Context

Three session-close and journal hygiene defects were identified and fixed in reviewed autoresearch commits on top of `8fb38fcd`:

1. `#490` (`58afd004`): The deferred `librarian_index` hint did not explicitly name `chough library index`.
2. Withdrawn-gate marking (`58b6435f`): `chough session close` did not mark withdrawn gates in the archived story.
3. `#489` (`25d27156`): `chough session close` did not name the recorded `native_change` in its report.

This change cherry-picks those three reviewed commits cleanly into a Chough-driven PR with a changelog fragment and full verification.
