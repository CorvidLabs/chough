---
change: fix-migrate-421
artifact: requirements
---

# Requirements

- `skill::update_advice` skips any host skill base that `uninspected(root, &base)` reports as uninspectable, matching `skill status` and `known_outdated`.
- `skill::update_advice` skips individual files whose `file_state` cannot be inspected and only counts states that `chough skill update` acts on (`"known-outdated"` and `"missing"`).
- Existing inspectable host skill copies with actionable states continue to emit follow-up update advice in `chough migrate --json`.
- No canonical spec contracts change (`--no-spec-change`).
