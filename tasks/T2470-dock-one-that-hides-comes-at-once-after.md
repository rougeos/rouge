---
id: T2470
title: Dock: one that hides comes at once after the screen's scale changed
status: done
owner: t061-frost
area: kit
created: 2026-12-28
updated: 2026-12-29T00:03Z
parent: T780
---

## Goal

When the scale of the screen changes while the dock is away, it can take up to 2 seconds until the dock comes at the edge. Measured in a check: 2.05 s once and 0.5 s once.

The likely reason: its program draws once a second while it is away, and needs two or three frames until the part that takes the pointer lies where the new scale has it. That is not proved.

It is rare, since a scale is changed in Settings. A way that seems right: normal frames for a moment after a new size or scale.

## Done when

- [x] The cause is read from the frame counts, not guessed
- [x] After a change of the screen's scale or size while the dock is away, it comes at the edge as fast as at any other time
- [x] At rest and away, its program draws no more often than today

## Log

- 2026-12-28T20:49Z started: Begun with the cause: a trial reads the frames of the dock's program and what it tells the compositor after a change of the scale.
- 2026-12-28T20:59Z The cause is read, from the program's own traffic with the compositor (trial gh-52382707278). After another scale the dock's part that takes the pointer needs four frames to lie right: one at the new size, then those of the bar's movement to its new middle. Away, these are one second apart, so it lay right after 2.0 s, and the dock came in the same instant.
  - Repaired in the compositor at 7fc80801de (kit/t2469-strip): for one second after another size or scale the program of a hidden dock gets its frame callbacks at the screen's pace, and once a second otherwise, as before.
  - Checks: a line in the compositor's step dock_hides (paces and rest) and one in the dock's part (the time to come). Runs: gh-52384284034 (arm64), gh-52384301787 (x86_64), gh-52384292480 (faults pace and always), gh-52384311661 (the dock's part and the fault).
- 2026-12-28T21:09Z The compositor's half is proved. Away, the program draws 2 to 3 times in 2.5 s, and 37 to 44 times in 0.7 s after another scale or size. Green with clippy and the unit tests on arm64 (gh-52384284034) and x86_64 (gh-52384301787), 52 lines each; both faults seen (gh-52384292480). The dock's own line is still running (gh-52384311661, and gh-52386072809 on x86_64).
- 2026-12-28T21:16Z The dock's own line did not run: a name in the check's function was used twice, and the check stopped there (gh-52384311661; the 49 lines before it passed). Repaired in the check alone, 28b611ec30. Again: gh-52387327302 (arm64, with the fault) and gh-52387347484 (x86_64); the one of x86_64 that would have stopped at the same place is ended (gh-52386072809).
- 2026-12-28T21:30Z checked: The cause is read from the frame counts, not guessed
- 2026-12-28T21:30Z checked: After a change of the screen's scale or size while the dock is away, it comes at the edge as fast as at any other time
- 2026-12-28T21:30Z checked: At rest and away, its program draws no more often than today
- 2026-12-28T21:30Z Proved at 28b611ec30 (kit/t2469-strip). Called right after a change of the scale while it was away, the dock is seen after 0.26 s three times out of three on arm64 (gh-52387327302) and after 0.21 s on x86_64 (gh-52387347484). With the fault put back it takes 1.6 to 1.9 s, and the line is red.
  - The dock's part: 61 passed on arm64; with the folders 81 on x86_64, types green.
- 2026-12-28T21:47Z On the tree of the 67th build (28b611ec30), read by the coordinator. Called right after another scale the dock is there after 0.21 to 0.26 s; before, 1.6 to 1.9 s.
- 2026-12-28T23:27Z In the 67th's joint tree with the strip under the dock (T2469); closed once it is on main.
- 2026-12-29T00:03Z done

## Result

On main with the sixty-seventh build (d3b0f05777). A dock that hides comes at once after the screen's scale has changed.
