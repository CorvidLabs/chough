---
change: name-unfolded-inbox-entries-in-chough-next
artifact: testing
---

# Testing

`cargo test --test next` passed 43 tests, including `next_names_unfolded_inbox_entries_before_they_are_folded` and `both_forms_stay_within_the_cap_with_totals_for_large_records`. The new test checks the empty inbox prints no Inbox line, then two entries from agent-2 print the count and `chough inbox fold` while Open questions stays none.
