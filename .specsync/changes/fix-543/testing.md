---
change: fix-543
artifact: testing
---

# Testing

## Evidence per requirement

| Requirement | Evidence (commit / run) | Result |
|---|---|---|
| REQ-cli-087 | failing-first test + green run on the fix commit | pending |
| REQ-cli-088 | failing-first test + green run on the fix commit | pending |

## Verification commands

- `cargo test --locked`
- `specsync check --spec cli --spec history --spec records --spec reporting`
- `chough cases check`

## Scenarios

1. Two open changes claiming the same new REQ id: ready on the second refuses
   and names the first (AC1).
2. Delta proposing an id equal to or below the tracked family maximum: refused
   with the maximum named (AC2).
3. Delta with unique, above-maximum ids: ready passes (AC3).
4. `checkpoint --close-gate` twice on the same gate: second close exits 0 with
   the already-closed-by line; record unchanged (AC4).
5. `checkpoint --close-gate` on a still-open gate closes it as today; a
   mismatched gate id still errors (AC5).