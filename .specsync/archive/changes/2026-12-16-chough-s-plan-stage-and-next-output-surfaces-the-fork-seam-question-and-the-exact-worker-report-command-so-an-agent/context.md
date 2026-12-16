# Context

Found by gemini stranger-lens run B (2026-12-14, verified): PR #445 shipped the fork
pattern as skill prose only — nothing in chough's runtime output (next, advance
reports) names the seam question or the worker-report command, so an agent that could
fork has no discovery path short of reading the skill files. Leif confirmed the
discovery gap in pi chat and picked fork-discoverability as the next dogfood lane.

Constraints: the pattern itself is prose (PR #445); this change only surfaces it.
Workers in the current batch will dogfood the inbox loop for real, so the exact
command shape matters — copy it verbatim from plan.md.
