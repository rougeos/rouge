---
id: T2933
title: Terminal: table lines and blocks are drawn by us, with no gaps between rows
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T16:42Z
parent: T2870
---

## Goal

The owner, 2026-12-31, on the comparison of fonts (T2870):

"I'm surprises that geist mono doesn't have gapless tables. Is that a line height issue?"

It is. A row in Terminal is 1.35 times the font's size, and the upright line in Geist Mono, IBM Plex Mono and Monaspace is shorter than that. Other fonts have longer ones, which then overlap.

Terminal should draw these characters itself, made to fit the cell, and take none of them from the font: the lines and corners, the double and heavy ones, the blocks and shades, and the dots and wedges that prompts and progress bars use.

## Done when

- [x] Table lines, corners, crossings and blocks join with no gap and no overlap in every font we may choose, at every text size from 9 to 24 and at scales 1, 1.25, 1.5 and 2
- [x] Lines are whole pixels thick and stand on whole pixels
- [ ] Drawing a full screen of them costs no more than letters do, measured

## Log

- 2026-12-31T10:52Z started
- 2026-12-31T10:52Z First version pushed on kit/t2933-box-drawing: Terminal draws lines, blocks, braille, wedges and sextants itself. Building and checking it now on a hosted runner.
- 2026-12-31T11:33Z Arm64 and x86 checks: 22 of 23 passed on the first try; the one failure was the test itself (a slant goes a little past its corner). Stills off screen look joined. Waiting on the second runs for the corrected check, clippy and figures. Full screens of braille cost far more than letters on the software painter; see the final numbers.
- 2026-12-31T12:08Z Done on kit/t2933-box-drawing (head e10b631f04), ready for the coordinator to review.
  - Terminal draws lines, blocks, shades, braille, prompt wedges and sextants itself. Stills off screen look joined, in Fira Code and in Commit Mono.
  - Checks pass on arm64 and x86; five of the six new ones fail without the change. The whole backend suite and the terminal-tabs part pass on arm64. No full kit run was started.
  - Cost on the software painter, 200x50, new screen: letters 7 ms, table rules 2 ms, a screen of mixed junctions 34 ms, a screen full of braille 270 ms (x86: 5, 1.4, 26, 187). So the third Done-when item is not met for dense screens.
- 2026-12-31T12:08Z checked: Table lines, corners, crossings and blocks join with no gap and no overlap in every font we may choose, at every text size from 9 to 24 and at scales 1, 1.25, 1.5 and 2
- 2026-12-31T12:08Z checked: Lines are whole pixels thick and stand on whole pixels
- 2026-12-31T12:09Z Lines, blocks and corners are drawn by the terminal itself and join, on both processors. A screen of table rules with text costs less than letters (2.1 ms against 7.1).
  - Braille goes back to the font: drawn dot by dot, a full screen of it took 190 to 270 ms without a graphics chip.
- 2026-12-31T12:16Z Braille is left to the font, as the coordinator asked. Merged kit/joint-86; checks are running on arm64 and x86.
  - A graph picture, font against drawn: the font's dots are not cut and every cell is alike, but the rows look banded (the gap between rows is about 3 times the gap between dots) and they are soft at 1x.
- 2026-12-31T12:26Z Head 552349ab3b on kit/t2933-box-drawing, with kit/joint-86 merged. The terminal's unit and pixel checks, the core and engine tests and clippy pass on arm64 and x86; notices pass. No whole run: that is for the joint branch.
- 2026-12-31T12:27Z Read and joined into the desktop's 86th build. Terminal draws table lines, corners, blocks and the wedges of shell prompts itself, so they join at every size and in every font. Checked by pixels on both processors.
  - The dots that graphs are made of (braille) stay with the font for now, and look banded. That is a piece of its own.
- 2026-12-31T12:27Z assigned: kit-coordinator
- 2026-12-31T16:42Z On main in build 86 (77bfc5ef59); its whole runs were green on both processors (desktop 52989870705, kit 52989867073).
  - Left: the cost of a full screen of blocks, measured (T2955 has the braille part).
