---
id: T2822
title: Terminal — Preview a smaller text size in the real terminal grid
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-31T03:47Z
parent: T507
---

## Goal

The owner, 2026-12-30, in T507

“Default text size in terminal is too big.
Yellow ring on focused terminal is too big. Let's make the content in non-focused terminal slightly less opaque.”

Terminal opens a split session in Apps/Terminal/Restored session. TerminalView has no text size setting. The renderer fixes TEXT at 13 pt before fitting the grid to whole pixels. Please give Apps a way to preview smaller text with the real terminal engine. Start by trying 12 pt and measure the fitted cells. The exact size is for review.

Apps handles the focus ring. Keep the background unchanged while slightly dimming inactive content. Tell Apps if this needs support from the control. The preview uses the T2815 module at 061b80ceed. If the new T2819 listeners are needed, tell Apps which base and module to use.

## Done when

- [x] Apps can render the real terminal text at a smaller size in the focused Terminal preview. State the actual cell dimensions at 1× and 2×.
- [ ] Keep the grid, selection, cursor and pointer positions in agreement. Coordinate the design round with T507 before settling a new default.

## Log

- 2026-12-30T23:46Z started
- 2026-12-30T23:46Z Starting: textSize and isDimmed on TerminalView, on branch kit/t2822-terminal-text from 1102251348.
- 2026-12-31T00:07Z textSize is on kit/t2822-terminal-text (head 9fdf936f3b), for the design round of T507, not settled: 13 without it, held within 9 to 24. Grid, pointer, selection and the size told follow it.
  - No isDimmed prop: opacity-80 (or 70) on an element round the view, over the terminal's own ground, leaves the ground exactly as it was (measured in the pictures).
  - Fitted cells with Fira Code, in device pixels: at 2x 11 and 11.5 pt are 14x31, 12 and 12.5 are 15x33, 13 is 16x35; at 1x 11, 11.5 and 12 are all 7x15, 12.5 and 13 are 8x18; at 1.5x 11 is 10x22, 11.5 and 12 are 11x24, 12.5 and 13 are 12x26.
  - Cell, resize and pointer tests passed on arm64 and x86_64 hosted runners, each red with its fault put in (runs 52865413918, 52865444322).
- 2026-12-31T00:12Z checked: Apps can render the real terminal text at a smaller size in the focused Terminal preview. State the actual cell dimensions at 1× and 2×.
- 2026-12-31T00:12Z Component and React tests passed with the built module on arm64 and x86_64 (322 of 322 components; runs 52867256108, 52867283904).
  - Pictures made off screen with the real engine at 1x, 1.5x and 2x in light and dark.
  - For Apps: merge kit/t2822-terminal-text at 9fdf936f3b into kit/t507-panels (merges cleanly; brings the T2819 listeners on useTerminal). The Mac module with the engine is run 52865097149.
  - Not settled: the size and the dimming are for the owner's design round in T507.
- 2026-12-31T00:12Z Looked at by the coordinator at 9fdf936f3b: 11, 12 and 13 in light, full and at 80 %. Handed to Apps for T507, where the owner chooses the size.
  - A second place found: selected inverse text is hard to read in dark (it was so before).
- 2026-12-31T00:17Z Accepted by the coordinator at 9fdf936f3b for the 83rd build: a size is only asked for, so nothing changes for an app that gives none.
- 2026-12-31T00:46Z In the 83rd build (kit/joint-83). Nothing is left for its author; it waits for that build's whole runs.
- 2026-12-31T00:46Z assigned: kit-coordinator
- 2026-12-31T01:29Z The core's interface list lacked textSize, found by T662's kit run. The list is being written on a hosted runner and goes into kit/joint-83.
- 2026-12-31T01:37Z The core's interface list has textSize now (kit/joint-83); a hosted runner wrote the same file, and all of the core's tests pass (gh-52879461499).
- 2026-12-31T03:47Z On main with the 83rd build of the desktop (6d5310e686). Left: the round for the size with T507, by Apps
