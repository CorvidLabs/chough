# Documentation verification

On 2026-10-31 the four Mermaid sources were rendered with **Mermaid 11.12.0** in
headless Chromium (Playwright 1.64.1, Chromium headless shell 1248) under Bun 1.4,
using `docs/diagrams/render.mjs`. The PNG previews were opened and inspected. On
2026-11-01 the same tooling re-rendered them after the stage gates, the closeout gate
step and the native status edge were corrected; `ownership.svg` came out
byte-identical, and the table shows the new preview sizes. On 2026-11-06 the same
renderer (Mermaid 11.12.0, Playwright 1.64.1, Chromium headless shell 1248, Bun 1.4.0)
re-rendered them for FLOW-18: `stages` draws skip from design to plan and names the
unlinked failure at test to accept, `lifecycle` closes the review gate with
`--close-gate`, and `ownership` says the librarian is on by default. `context.svg` came
out byte-identical, and the PNG previews of the other three were opened and inspected.
On 2026-12-22 `render.mjs` rendered the two `attest` diagrams with Mermaid 11.17.2 and
Playwright 1.64.1, replacing hand-drawn SVGs that had no arrowheads. Both PNG previews
were opened and inspected; the other four diagrams were not changed.
`tests/docs.rs` now fails when a source's labels are missing from its SVG or a page's
Mermaid block differs from its source.

| Source | Committed render | Preview | Inspection |
|---|---|---|---|
| [ownership.mmd](diagrams/ownership.mmd) | [ownership.svg](diagrams/ownership.svg) | 1752 × 793 | Labels readable; every arrow reaches its node; the dotted edge marks the librarian, on by default and possible to turn off (re-rendered 2026-11-06) |
| [stages.mmd](diagrams/stages.mmd) | [stages.svg](diagrams/stages.svg) | 870 × 1276 | Main path top to bottom with labelled gates; skip only on design to plan; back edges dotted; release only from done; side stages and the checkpoint tied to "any stage"; every edge label sits on its own edge with an opaque background, and no edge crosses another edge's label (re-rendered 2026-11-06) |
| [lifecycle.mmd](diagrams/lifecycle.mmd) | [lifecycle.svg](diagrams/lifecycle.svg) | 489 × 1643 | Human review before `review`, `ship` and archive; push and hosted CI only after the archive and done move (re-rendered 2026-11-05 for #122); the review gate closed with `--close-gate`, the flag on one line (re-rendered 2026-11-06); changes requested loop back; release dotted and conditional |
| [context.mmd](diagrams/context.mmd) | [context.svg](diagrams/context.svg) | 1180 × 636 | Inputs reach the packet; limits feed it explicitly; native status joins at chough next |
| [attest.mmd](diagrams/attest.mmd) | [attest.svg](diagrams/attest.svg) | 1552 × 315 | Key or wallet to root and delegated capabilities, offline verification, the anchor note, an authenticated gate decision, and commit provenance; every arrow has a head and every label sits on its own edge (re-rendered 2026-12-22) |
| [attest-v2.mmd](diagrams/attest-v2.mmd) | [attest-v2.svg](diagrams/attest-v2.svg) | 1552 × 204 | The hybrid design of the [RFC](attest-pq-rfc.md), human root to orchestrator to worker, with every label readable (re-rendered 2026-12-22) |

Two problems were found and fixed before this record. The first `stages` render was
1552 × 179, with crowded labels near `done` and an unconnected checkpoint node, so it
was redrawn top to bottom. In `lifecycle`, a label wrapped inside `--commit` and was
reworded.

A later review found that the 1079 × 1142 `stages` render drew the build to test
edge through its own wrapped gate label: with SVG text labels, Mermaid 11.12.0
left-aligns a wrapped edge label beside the edge instead of centring it on the edge.
`stages.mmd` now sets `htmlLabels: true` in its front matter, so its labels are HTML
inside `foreignObject` and are centred, with an opaque background. The other three
diagrams keep the SVG text labels set in `render.mjs`; this `htmlLabels` change left
their SVGs byte-identical to the earlier 2026-11-01 render. A viewer that does not render
`foreignObject` shows the `stages` boxes and edges without their text; browsers and
GitHub do render it.

## Earlier record (PR #1)

Kept as written; it describes the three diagrams of that documentation correction,
which the four diagrams above replace.

> For the 2026-10-31 documentation correction, all three Mermaid sources were
> rendered with **Mermaid 11.17.2**
> under local headless Chromium build **1248**, using Playwright and Bun **1.4.0**.
> The rendered PNG previews were opened and visually inspected: labels were readable,
> connectors reached the intended nodes, and no clipping or overlap was observed.
> 
> | Source | Committed render | Preview dimensions |
> |---|---|---|
> | [ownership.mmd](diagrams/ownership.mmd) | [ownership.svg](diagrams/ownership.svg) | 934 × 628 |
> | [context.mmd](diagrams/context.mmd) | [context.svg](diagrams/context.svg) | 1144 × 624 |
> | [lifecycle.mmd](diagrams/lifecycle.mmd) | [lifecycle.svg](diagrams/lifecycle.svg) | 581 × 2032 |
> 
> Temporary PNG review artifacts were saved beneath `/tmp/chough-docs-review-20261031/`.
> The lifecycle render now labels conditional visual design, acceptance before
> native closeout and optional release as agreed design. The ownership label refers
> to actual project command results rather than implying a delivery integration.
> Those machine-local previews are not required to read the committed documentation.
> The SVG files are the reviewable rendered artifacts; the Markdown pages also carry
> their Mermaid source blocks for GitHub rendering and editing.

## Reproduce the render

The helper installs nothing; point it at local modules:

```sh
MERMAID_SCRIPT=/path/to/node_modules/mermaid/dist/mermaid.min.js \
PLAYWRIGHT_MODULE=/path/to/node_modules/playwright/index.mjs \
CHOUGH_DIAGRAM_SCREENSHOTS=/tmp/chough-diagram-review \
bun docs/diagrams/render.mjs
```

It fails if Mermaid cannot render a source or a diagram has invalid bounds, writes
SVGs beside the sources and optionally saves PNGs. Rendering alone is not visual
verification; inspect the images after changing a diagram.

This record covers documentation only. Product tests, structural checks, exercises,
CI and native lifecycle state have their own records; see
[the CLI testing companion](../specs/cli/testing.md).
