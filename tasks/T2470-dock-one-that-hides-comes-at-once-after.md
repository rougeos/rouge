---
id: T2470
title: Dock: one that hides comes at once after the screen's scale changed
status: in-progress
owner: t061-frost
area: kit
created: 2026-12-28
updated: 2026-12-28T20:59Z
parent: T780
---

## Goal

When the scale of the screen changes while the dock is away, it can take up to 2 seconds until the dock comes at the edge. Measured in a check: 2.05 s once and 0.5 s once.

The likely reason: its program draws once a second while it is away, and needs two or three frames until the part that takes the pointer lies where the new scale has it. That is not proved.

It is rare, since a scale is changed in Settings. A way that seems right: normal frames for a moment after a new size or scale.

## Done when

- [ ] The cause is read from the frame counts, not guessed
- [ ] After a change of the screen's scale or size while the dock is away, it comes at the edge as fast as at any other time
- [ ] At rest and away, its program draws no more often than today

## Log

- 2026-12-28T20:49Z started: Begun with the cause: a trial reads the frames of the dock's program and what it tells the compositor after a change of the scale.
- 2026-12-28T20:59Z The cause is read, from the program's own traffic with the compositor (trial gh-52382707278). After another scale the dock's part that takes the pointer needs four frames to lie right: one at the new size, then those of the bar's movement to its new middle. Away, these are one second apart, so it lay right after 2.0 s, and the dock came in the same instant.
  - Repaired in the compositor at 7fc80801de (kit/t2469-strip): for one second after another size or scale the program of a hidden dock gets its frame callbacks at the screen's pace, and once a second otherwise, as before.
  - Checks: a line in the compositor's step dock_hides (paces and rest) and one in the dock's part (the time to come). Runs: gh-52384284034 (arm64), gh-52384301787 (x86_64), gh-52384292480 (faults pace and always), gh-52384311661 (the dock's part and the fault).
