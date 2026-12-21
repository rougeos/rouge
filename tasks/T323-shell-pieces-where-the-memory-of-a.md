---
id: T323
title: Shell pieces: where the memory of a framework process goes (360 MB for a gradient), and what cuts it
status: in-progress
owner: memory agent
area: kit
created: 2026-12-21
updated: 2026-12-21T10:08Z
---

## Goal

Measured by the base system's coordinator on the lab PC on 2026-12-21 (an Nvidia card, main at d3345665, our session, idle): the process that draws the desktop's background, a gradient, is 360 MB resident (shared pages included); the whole session holds 163 MB of anonymous memory and 490 MB of file pages; our compositor is 98 MB resident.

That is a lot for one shell piece, and the bar, the dock, the launcher and the notifications are each planned as a piece of that kind. Earlier numbers of ours point the same way (a shell-surface process 291 MB with a GPU, the painter about 100 MB).

Find where the memory of a framework process goes, on Linux, and what would cut it: first what one piece costs by itself and what it shares with the next (so that the cost of five pieces is known, not guessed), then the cuts, ranked, each with its measurement.

It ends in a choice for the shell's shape if the numbers call for one (one process for all the shell's surfaces, or one each).

## Done when

- [ ] The breakdown of one idle shell piece on Linux: private against shared (proportional and unique set sizes), by kind: the JavaScript engine and its heap, the renderer and the GPU driver's mappings, fonts and text, our own code and data; on the software painter and on a GPU
- [ ] The cost of the second, third and fifth piece measured (what is really shared), and of one process holding several surfaces
- [ ] A ranked list of cuts, each with its measured saving and its cost, and what is not ours to cut (a driver's mappings)
- [ ] If the numbers call for it: the options for the shell's shape put to the owner, with the measurements

## Log

- 2026-12-21T10:08Z started
