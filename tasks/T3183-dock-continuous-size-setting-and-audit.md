---
id: T3183
title: Dock: continuous size setting and audit/fix behavior with many items
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T01:44Z
parent: T780
---

## Goal

Support a user-adjustable Dock size setting in shell-dock and audit/fix how the dock behaves when many items are present.

The owner, 2027-01-01: "Needed setting: dock size. Also to check: dock behavior when many items."

Current state in desktop/apps/shell-dock/src/dockGeometry.ts:
1. Dock size: dockSettings.size only accepts 'regular' (48 pt) and 'small' (40 pt). Extend it to support a numeric/continuous tile size (e.g. 28-64 pt or 32-72 pt, default 48 pt, staying backwards-compatible with existing 'regular'/'small' rows) so Settings can drive it live via a slider, updating the dock surface and compositor reservedHeight immediately.
2. Many items (audit + fixes):
   - metricsFor() currently shrinks tile size 1 pt at a time down to SMALLEST_TILE = 16 pt, but past 16 pt layoutDock() overflows past the screen's left and right edges without clamping or overflow handling.
   - reservedHeight(size) (dockGeometry.ts:64) uses TILES[size] (the unshrunk preference) instead of the actual shrunk tile height, leaving an empty dead gap between maximized windows and a shrunk dock.
   - Check visual and interaction quality with 15, 25, and 40+ items (apps + folders + minimized windows) at 1280 and 1440 widths: icon/corner proportions, running-indicator dot legibility, tooltip alignment, folder popover placement, drag-to-reorder hit targets, and extreme-overflow behavior (never clipping off screen).

Coordinate the dockSettings schema / range with apps-coordinator for Settings.

## Done when

- [ ] shell-dock supports a continuous Dock size setting (backwards-compatible with regular/small) and updates reservedHeight live
- [ ] Dock behavior with many items audited and fixed: reservedHeight tracks actual shrunk dock height, extreme item counts never clip off-screen, and icons/dots/tooltips/popovers/drag-reorder remain clean
- [ ] Verified visually in Canvas/screenshots (15, 25, 40+ items) and with automated tests on both architectures

## Log

- 2027-01-02T01:44Z Queued by Kit for Desktop 98. Both faults are there in the code as described. In two pieces:
  - First the size as a number with live change, so that Apps can build the slider (T3184). The old words go on meaning 48 and 40
  - Then the many items, with pictures at 15, 25 and 40
  - To watch: when the dock shrinks or grows by a point as a window is minimized, the windows that fill the screen change size with it. It has to happen once and with the dock's own movement, not at each step
  - To choose from pictures: what gives way once the icons are at their smallest. Nothing may leave the screen
- 2027-01-02T01:44Z Settled by Kit with Apps, for the slider (T3184):
  - The range is 32 to 72 in whole points, 48 at first
  - One place to import, as for hiding the dock: read the size, write it, and the three constants. Settings names no table
  - Each step of a drag may be written: a write happens only when the whole point changes, so some 40 at most from one end to the other. The dock follows each; the room it keeps below windows follows once the size has been still for a moment, so that windows do not change size at each step
  - The dock says when it is smaller than chosen because it is full, so that Settings can say so in one line
  - Hide stands on the same page, by the row that is there
