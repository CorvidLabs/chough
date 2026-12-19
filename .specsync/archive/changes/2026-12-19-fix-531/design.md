---
change: fix-531
artifact: design
---

# Design

One shared attribution function, three surfaces, no new module file (coverage
stays 100% without touching `specs/cli/cli.spec.md`'s files list):

1. `src/change.rs` grows the attribution core and the `chough change audit`
   wrapper:
   - open changes are read from the local `.specsync/changes/<id>/state.json`
     files (`id`, `affected_paths`, `state`) — no native read;
   - `attribute_lines` classifies each audit finding line: `error:`/`warning:`
     whose named token is an open change id belongs to that change (the session's
     native change is "yours", any other is "not yours"); the path-coverage line
     splits its path list and attributes each path to the change declaring it;
     anything else stays unattributed and is never rewritten;
   - the wrapper runs `specsync change audit`, passes its stdout, stderr and exit
     code through unchanged (DRIVE-20), then appends the attribution block.
2. `fledge.toml`: the `audit` task becomes `chough change audit`, so the ci,
   verify and pre-push lanes label findings.
3. `src/main.rs` (`chough next`): when at least one open change other than the
   session's native change exists, next runs the audit once natively and reports
   the same attribution in its view and text; otherwise nothing changes and no
   extra native read happens. The help text and docs say so (FLOW-18).
4. `src/doctor.rs`: the same conditional native audit feeds an advisory
   `audit_attribution` finding that lists each other-change finding with its
   owner and the wait-or-ask advice, and never makes `chough doctor` exit 1.

Old input still passes: a clean audit, a single-change tree, or unrecognized
lines produce no attribution lines and no behaviour change.