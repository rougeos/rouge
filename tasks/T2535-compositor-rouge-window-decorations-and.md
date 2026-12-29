---
id: T2535
title: Compositor: Rouge window decorations and rounded corners for Chromium and CSD apps
status: queued
owner: t2535-own-frames
area: kit
created: 2026-12-29
updated: 2026-12-29T05:02Z
---

## Goal

Owner feedback from testing Station01 (2026-12-28): 'Chrome window doesn't have our window decorations, nor our rounded corners.'

Investigate why Chromium on Station01 renders without Rouge's server-side window decorations and without our rounded window corners (e.g. Chromium choosing CSD over xdg-decoration SSD, or compositor not applying rounded-corner clipping to CSD/third-party windows).

Fix in compositor (and coordinate with os-coordinator if any Chromium/browser default flag or policy is needed) so Chromium windows show Rouge window decorations and rounded corners cleanly on Station01.

## Done when

- [ ] Chromium on Station01 renders with Rouge's window decorations (or agreed chrome policy) and continuous rounded corners
- [ ] Verified on both software/headless compositor checks and real GPU rendering (Station01)

## Log

- 2026-12-29T04:43Z assigned: t2535-own-frames
- 2026-12-29T04:43Z Found: Chromium tells the desktop that it draws its own frame, and does. The desktop rounds and shades only windows that ask for it or that it frames itself, so Chrome keeps its own look.
  - Two parts: our corners and shadow around every window that draws its own frame, and our title bar on Chrome by default if Chrome can be told so.
- 2026-12-29T04:47Z A built (46c9d50047): our corners and shadow around a window that says it draws its own frame or draws outside its geometry; neither: left square. The whole compositor suite (arm64, 3 parts) and the neighbors with unit tests, clippy and a frame-cost trial (x86_64) are running.
- 2026-12-29T05:02Z Owner feedback from Station01 (2026-12-28): 'Same for Firefox: not showing our standard window controls.' Check both Chromium and Firefox so standard Rouge window decorations/controls and rounded corners are handled cleanly.
- 2026-12-29T05:02Z The owner on the same day: 'Same for Firefox: not showing our standard window controls.' A second agent looks at Firefox: what it takes for our title bar and buttons, and what it looks like with its own.
  - Both browsers come to the owner in one question, with pictures.
