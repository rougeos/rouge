---
id: T2955
title: Terminal: graphs made of dots are even, and cost no more than letters
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T12:27Z
parent: T2933
---

## Goal

Programs such as btop draw their graphs with braille characters. In the font these dots leave a gap between one row of cells and the next, so that a graph looks cut into bands. At 1x they are soft as well.

Drawn by us, the dots are even and the graph reads as one area. Both were put side by side in T2933. But as single rectangles a full screen of them took the software painter 190 to 270 ms, against 7 ms for letters, so they were left to the font.

A way to look at first: each of the 256 characters is made once for the cell's size as a small picture, and drawn from there as a letter is.

## Done when

- [ ] A graph of a program such as btop has evenly spaced dots, with no bands between rows, at 1x and 2x.
- [ ] A full screen of them costs the software painter about as much as a screen of letters. The figure is in kit/docs/terminal.md.
