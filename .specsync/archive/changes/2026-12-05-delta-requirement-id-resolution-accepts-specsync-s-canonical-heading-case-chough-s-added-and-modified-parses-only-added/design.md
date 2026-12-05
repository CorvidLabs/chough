---
change: delta-requirement-id-resolution-accepts-specsync-s-canonical-heading-case-chough-s-added-and-modified-parses-only-added
artifact: design
---

# Design

src/stage.rs `added_and_modified`: match the section heading
case-insensitively on the operation word (Ascii case-insensitive eq_ignore_ascii_case
against "added"/"modified"), keeping the rest of the logic. Update the unit
test at src/stage.rs:3073 to cover both spellings.
