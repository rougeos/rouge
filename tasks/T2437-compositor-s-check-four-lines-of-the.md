---
id: T2437
title: Compositor's check: four lines of the step dialogs are red together in one run of eight
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T17:22Z
---

## Goal

The step `dialogs` of the compositor's headless check is red now and then, always with the same four lines (T820), the first of them being:

- `and uses no press for it: the last one still brings another app's window forward`

The second app asks for its window with the token of the last press, and is refused: its window asks for attention instead. The three lines after it start from the order of windows this one leaves, so they are red with it.

Measured on the build machine on 2026-12-28, four runs at a time, painter pixman, on kit/t2389-after-menu at 56da266e4:

- 4 red of 32 runs with that branch's change.
- 4 red of 32 runs with the change taken out, so it is not the change.

The four lines were green in the compositor's last whole runs. Whether the fault is the check's or the compositor's is not known.

## Done when

- [ ] Why the second app's window does not come forward in those runs is known, and written here
- [ ] The step `dialogs` is green 64 times in a row on the machine where it was red, with no longer time limit and no sleep added

## Log

- 2026-12-28T17:22Z A second red line of the same step, by itself: `once the dialog's app does not answer, the close button asks the app to close: 0`.
  - Measured with the step running alone, in turn: red in 1 of 12 runs with that branch's change and in 2 of 12 without it, so it is not the change either. With four runs at a time it was red in none of 64.
  - At each red nothing holds the window, the window has the keyboard and its app answers; the app has had no close yet when it is asked. The four T820 lines: 2 of 12 with and 0 of 12 without.
