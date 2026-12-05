---
change: delta-requirement-id-resolution-accepts-specsync-s-canonical-heading-case-chough-s-added-and-modified-parses-only-added
artifact: testing
---

# Testing

- cargo test (unit tests for both heading spellings).
- Live validation: tob's REQ-core-50 case resolves after the fix.

## Requirement evidence

| Requirement | Evidence |
|-------------|----------|
| REQ-cli-073 | cargo test --bin chough 134/0 incl. added_and_modified_accepts_canonical_heading_case (canonical, legacy, and removed-section spellings); installed binary validated live in tob:  and  both resolve where they previously refused. |
