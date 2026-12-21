---
id: T131
title: A system emoji font: existing sets compared beside Apple's, then use one or redraw
status: queued
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T02:07Z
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
