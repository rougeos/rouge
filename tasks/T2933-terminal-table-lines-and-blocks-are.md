---
id: T2933
title: Terminal: table lines and blocks are drawn by us, with no gaps between rows
status: in-progress
owner: t2933-box-drawing
area: kit
created: 2026-12-31
updated: 2026-12-31T11:33Z
parent: T2870
---

## Goal

The owner, 2026-12-31, on the comparison of fonts (T2870):

"I'm surprises that geist mono doesn't have gapless tables. Is that a line height issue?"

It is. A row in Terminal is 1.35 times the font's size, and the upright line in Geist Mono, IBM Plex Mono and Monaspace is shorter than that. Other fonts have longer ones, which then overlap.

Terminal should draw these characters itself, made to fit the cell, and take none of them from the font: the lines and corners, the double and heavy ones, the blocks and shades, and the dots and wedges that prompts and progress bars use.

## Done when

- [ ] Table lines, corners, crossings and blocks join with no gap and no overlap in every font we may choose, at every text size from 9 to 24 and at scales 1, 1.25, 1.5 and 2
- [ ] Lines are whole pixels thick and stand on whole pixels
- [ ] Drawing a full screen of them costs no more than letters do, measured

## Log

- 2026-12-31T10:52Z started
- 2026-12-31T10:52Z First version pushed on kit/t2933-box-drawing: Terminal draws lines, blocks, braille, wedges and sextants itself. Building and checking it now on a hosted runner.
- 2026-12-31T11:33Z Arm64 and x86 checks: 22 of 23 passed on the first try; the one failure was the test itself (a slant goes a little past its corner). Stills off screen look joined. Waiting on the second runs for the corrected check, clippy and figures. Full screens of braille cost far more than letters on the software painter; see the final numbers.
