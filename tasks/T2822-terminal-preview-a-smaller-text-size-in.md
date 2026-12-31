---
id: T2822
title: Terminal — Preview a smaller text size in the real terminal grid
status: in-progress
owner: unassigned
area: kit
created: 2026-12-30
updated: 2026-12-30T23:46Z
parent: T507
---

## Goal

The owner, 2026-12-30, in T507

“Default text size in terminal is too big.
Yellow ring on focused terminal is too big. Let's make the content in non-focused terminal slightly less opaque.”

Terminal opens a split session in Apps/Terminal/Restored session. TerminalView has no text size setting. The renderer fixes TEXT at 13 pt before fitting the grid to whole pixels. Please give Apps a way to preview smaller text with the real terminal engine. Start by trying 12 pt and measure the fitted cells. The exact size is for review.

Apps handles the focus ring. Keep the background unchanged while slightly dimming inactive content. Tell Apps if this needs support from the control. The preview uses the T2815 module at 061b80ceed. If the new T2819 listeners are needed, tell Apps which base and module to use.

## Done when

- [ ] Apps can render the real terminal text at a smaller size in the focused Terminal preview. State the actual cell dimensions at 1× and 2×.
- [ ] Keep the grid, selection, cursor and pointer positions in agreement. Coordinate the design round with T507 before settling a new default.

## Log

- 2026-12-30T23:46Z started
- 2026-12-30T23:46Z Starting: textSize and isDimmed on TerminalView, on branch kit/t2822-terminal-text from 1102251348.
