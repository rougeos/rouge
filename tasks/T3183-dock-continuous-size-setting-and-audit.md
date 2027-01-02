---
id: T3183
title: Dock: continuous size setting and audit/fix behavior with many items
status: done
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T07:13Z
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

- [x] shell-dock supports a continuous Dock size setting (backwards-compatible with regular/small) and updates reservedHeight live
- [x] Dock behavior with many items audited and fixed: reservedHeight tracks actual shrunk dock height, extreme item counts never clip off-screen, and icons/dots/tooltips/popovers/drag-reorder remain clean
- [x] Verified visually in Canvas/screenshots (15, 25, 40+ items) and with automated tests on both architectures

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
- 2027-01-02T04:19Z Piece 1 is on kit/t3183-dock-size-number at 1e6945a006.
  - For Settings: import { dockSettings, setDockSize, setDockHiding, DOCK_SMALLEST, DOCK_LARGEST, DOCK_USUAL } from '@rouge-kit/system/dock-settings' ({ size, isHiding, isFull }).
  - Types and Node tests pass on a Mac (one flood timing test fails there under load, also on main). Not yet run on Linux or in a running Dock.
- 2027-01-02T04:32Z Piece 1 on Linux, both processors (gh-53247455104, gh-53247463965, at c674b86578): dock, keep-folder and dock-keys parts and 108 Node tests pass; the size follows each step and the room changes once (81 to 105).
  - Three folder picture checks failed on the check's own screen position (surface is taller now); fixed and running again.
  - Piece 2 pushed: room of the drawn size, nothing leaves the screen. Crowded-dock check running.
- 2027-01-02T04:36Z Coordinator: the first half's interface is read and accepted at c674b86578, and Apps has been told that it can build the slider on it (T3184). Still open: the second half, many items, with its pictures.
- 2027-01-02T04:38Z Both pieces are on kit/t3183-dock-size-number at 5f4cf45c4a. Hosted parts pass on both processors: dock (with the size and crowded checks), keep-folder, dock-keys, folders; and on arm64 not-answering, start-fails, stuck-question.
  - Open: what gives way once icons are very small (pictures with the coordinator). No whole run yet.
- 2027-01-02T04:38Z checked: shell-dock supports a continuous Dock size setting (backwards-compatible with regular/small) and updates reservedHeight live
- 2027-01-02T04:38Z checked: Verified visually in Canvas/screenshots (15, 25, 40+ items) and with automated tests on both architectures
- 2027-01-02T04:39Z Coordinator: looked at the pictures of 25, 40 and 80 items and of the running Dock. Accepted for Desktop 98 as built: the icons shrink until all fit, and nothing leaves the screen.
  - Before it joins: the folder's card keeps a margin from the screen's edge, and a hidden Dock is checked while its size changes
  - What gives way beyond some 40 items is a task of its own
- 2027-01-02T04:49Z Two follow-ups done at 53b3547c64, passing on both processors (gh-53249498622, gh-53249503924): a folder's card on a full Dock now ends with the bar, clear of the screen's sides; a hidden Dock keeps no room while its size changes and comes back at the new size. No job of this task is still running.
- 2027-01-02T04:49Z Coordinator: the last two pieces are read and accepted at 53b3547c64 (the folder's card keeps clear of the screen's edge; a hidden Dock comes back at its new size). Joined into kit/joint-98 for Desktop 98. Left: 98's whole run, and a look on a real computer.
- 2027-01-02T07:13Z checked: Dock behavior with many items audited and fixed: reservedHeight tracks actual shrunk dock height, extreme item counts never clip off-screen, and icons/dots/tooltips/popovers/drag-reorder remain clean
- 2027-01-02T07:13Z done

## Result

On main with Desktop 98 (3674a48aae). The Dock's size is a number from 32 to 72 that Settings and the Dock can set, and with many items the icons shrink until all fit. Checked on both processors; not yet looked at on a real computer. What gives way at the smallest icons is T3190.
