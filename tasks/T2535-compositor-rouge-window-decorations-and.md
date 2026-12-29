---
id: T2535
title: Compositor: Rouge window decorations and rounded corners for Chromium and CSD apps
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T04:42Z
---

## Goal

Owner feedback from testing Station01 (2026-12-28): 'Chrome window doesn't have our window decorations, nor our rounded corners.'

Investigate why Chromium on Station01 renders without Rouge's server-side window decorations and without our rounded window corners (e.g. Chromium choosing CSD over xdg-decoration SSD, or compositor not applying rounded-corner clipping to CSD/third-party windows).

Fix in compositor (and coordinate with os-coordinator if any Chromium/browser default flag or policy is needed) so Chromium windows show Rouge window decorations and rounded corners cleanly on Station01.

## Done when

- [ ] Chromium on Station01 renders with Rouge's window decorations (or agreed chrome policy) and continuous rounded corners
- [ ] Verified on both software/headless compositor checks and real GPU rendering (Station01)
