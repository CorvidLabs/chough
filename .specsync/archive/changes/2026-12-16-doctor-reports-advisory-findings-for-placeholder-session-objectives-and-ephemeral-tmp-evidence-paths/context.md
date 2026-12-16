---
change: doctor-reports-advisory-findings-for-placeholder-session-objectives-and-ephemeral-tmp-evidence-paths
artifact: context
---

# Context

Two concrete 2026-12-16 dogfood lessons:
1. Four snake dogfood sessions left their objective at the default placeholder (`Describe the current objective before beginning work.`), causing `chough stage advance` to derive placeholder journal post filenames at closeout.
2. macOS's daily temp reaper destroyed audit evidence stored in system temp directories. An advisory `chough doctor` check catches both early without breaking existing workflows or exiting 1.
