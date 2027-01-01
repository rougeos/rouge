---
id: T3006
title: Web view: match Rouge cursors 100% across all web cursor types
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T07:14Z
---

## Goal

Every cursor shown over a web view must match Rouge's own cursor set 100%, with zero fallback to Chromium, Blink, or generic X11/Adwaita bitmaps.

Owner (2026-12-31): "Webkit feedback: we need to make sure the cursor matches the ROuge cursor 100%."

This applies to our current web view and is a hard requirement for the from-source Chromium web engine (Step 5, T3001):

- Map every standard CSS/Blink cursor type (default, pointer, text, vertical-text, move, grab, grabbing, all resize directions, not-allowed, no-drop, crosshair, cell, copy, alias, context-menu, help, wait, progress, zoom-in, zoom-out, col-resize, row-resize) directly to Rouge's own cursor shapes (coordinating with T160 for any remaining un-drawn Rouge cursor kinds).
- Preserve correct HiDPI scaling and hotspots for both Rouge system cursors and CSS custom `url(...)` cursors.
- Ensure cursor updates cross the web view / compositor boundary without flicker or stale shapes when moving between web content and native chrome.

## Done when

- [ ] Every standard CSS cursor type over a web view resolves to Rouge's own cursor shape (no Chromium/Blink/Adwaita default cursor bitmaps), with any missing Rouge cursor kinds tracked or completed via T160
- [ ] HiDPI scaling, hotspots, and CSS custom url(...) cursors render accurately and hand off cleanly between web content and native UI
- [ ] Verified in both the current web view and carried forward as a required acceptance check in the from-source Chromium web engine (Step 5)

## Log

- 2027-01-01T07:14Z Read in the code, not tried: today's web view already turns each standard cursor of a page into one of ours by its kind, and never takes the engine's picture (web-cef, view.rs). What is missing:
  - A page's own picture, url(…), is not taken over: our plain arrow shows in its place. Its picture, its point and its scale must reach the compositor, with a bound on the size.
  - no-drop shows as not-allowed. Whether it has a shape of its own belongs to T160.
  - A check that walks every kind over a real page, and the change from page to window and back, is not there.
