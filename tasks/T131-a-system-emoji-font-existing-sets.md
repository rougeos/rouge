---
id: T131
title: A system emoji font: existing sets compared beside Apple's, then use one or redraw
status: in-progress
owner: t131-emoji
area: kit
created: 2026-12-18
updated: 2026-12-23T04:20Z
---

## Goal

The owner, 2026-12-18: "New task, no need to tackle right now, but maybe when we're done with cursors: we need a system emoji font. We'll compare existing sets next to the Apple one, like we did for cursors, and decide if we use one or redraw them."

Not started; it follows the cursors (T101).

First a review like the cursor one (T093):
- the open emoji sets, each with its licence, coverage of the current Unicode emoji list (skin tones, sequences, flags), format (color font tables, vector or bitmap), size, how it draws at text sizes on 1x and 2x, and whether our renderer and the toolkits of third-party apps can draw its format;
- shown side by side with Apple's set as reference on a private review page (Apple's artwork never in a tracked file, a commit or CI).

Then the owner chooses: use one, or draw our own.

## Done when

- [ ] A private review page comparing the open sets beside Apple's, with licence, coverage, format and rendering at text sizes
- [ ] The owner's choice recorded as a decision; if a set is used, its licence checked against the project's (Q71)

## Log

- 2026-12-23T03:49Z started
- 2026-12-23T03:49Z assigned: t131-emoji
- 2026-12-23T03:49Z The coordinator, 2026-12-22: started, on the owner's question ("Do we have an agent who works on finding a good emoji font?"). Its condition is met: the cursors reached their first version.
  - Handed to a review agent: the open sets with licence, coverage, formats and what can draw each here, and one self-contained comparison page with Apple's set drawn by the viewer's own system font, so that none of its artwork is copied.
  - No font is added to the repository and nothing is chosen: the page goes to the owner as a private page, then the choice.
- 2026-12-23T03:51Z Started the review: reading what each open set publishes
  - current Unicode list: Emoji 18.0 (3,963 fully-qualified emoji in its test file)
  - candidates found so far: Noto Color Emoji (2D, and a new 3D style), Twemoji (artwork only upstream; fonts are community builds), OpenMoji, Fluent Emoji (artwork only; a community webfont), Blobmoji (archived 2024), Tossface
  - fonts and pictures are kept outside the repository, in the gitignored build folder
- 2026-12-23T04:07Z Coverage measured from each set's own files against the Emoji 18.0 test list (3,963 emoji)
  - Noto Color Emoji 2.057 (bitmap and vector builds) and Noto 3D 3.054: 3,963, all of 18.0
  - OpenMoji 17.0 and Twemoji 17.0.3: 3,944, everything up to 17.0, none of 18.0's 19
  - Blobmoji (archived): 3,788; Tossface 1.6.1: 3,664
  - Fluent (Microsoft's artwork, community font build): 3,145; no country flags, no families, no mixed skin tones
  - method: shaped every sequence with HarfBuzz, counted it when it gives one glyph that has color data
  - sample subsets made for the page (about 130 emoji), and the renderer's color table support read from its sources
- 2026-12-23T04:20Z Comparison page made, for the coordinator to publish as a private page (4.2 MB, one self-contained file, kept untracked in the worktree's build folder)
  - columns: Apple (the viewer's own system font, no artwork copied), Noto Color Emoji, Noto 3D, Twemoji, OpenMoji, Fluent Color, Flat, High Contrast and 3D, Blobmoji; 130 sample emoji at 64 px and at 16, 20 and 28 px, light and dark
  - checked in headless Chromium 159: no network request, every glyph cell drawn by its own set's font, a set's missing emoji shown as a mark (never another font's glyph)
  - found: OpenMoji's own font draws 973 of its 3,944 sequences wrongly in Chromium (parts side by side, empty keycaps); Noto, Fluent, Blobmoji and Tossface draw as HarfBuzz predicts
  - renderer at the pinned commit (from its sources): draws COLR v0 and v1, CBDT and sbix; not SVG-in-OpenType
  - licences: Noto OFL 1.1; Twemoji CC BY 4.0; OpenMoji CC BY-SA 4.0; Fluent MIT; Blobmoji OFL and Apache 2.0; Tossface its own (no modified versions)
  - not shown: Tossface (its licence forbids modified versions, a subset is one)
  - full downloads removed; nothing tracked was changed; done on my side, the choice is the owner's
