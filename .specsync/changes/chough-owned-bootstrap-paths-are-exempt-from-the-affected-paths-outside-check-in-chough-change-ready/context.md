---
change: chough-owned-bootstrap-paths-are-exempt-from-the-affected-paths-outside-check-in-chough-change-ready
artifact: context
---

# Context

# Context

Dogfood runs 1-2 (2026-12-14, throwaway repos) hit it end to end: after chough init, every
chough-owned bootstrap file (.agents skill tree, .chough records, .specsync baseline,
hi/, INTENT.md, knowledge/, .gitattributes) reports as outside the declared paths, and
the ready() fix line grows on each retry. Root cause: ready.rs exempts only SPECSYNC_OWN
(two files); nothing covers the rest of chough's own bootstrap surface. Leif's standing
direction 2026-12-14: dogfood chough on itself; observe and improve.
