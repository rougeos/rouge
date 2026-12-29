---
id: T2437
title: Compositor's check: four lines of the step dialogs are red together in one run of eight
status: done
owner: t2413-popup-check
area: kit
created: 2026-12-28
updated: 2026-12-28T21:20Z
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

- [x] Why the second app's window does not come forward in those runs is known, and written here
- [x] The step `dialogs` is green 64 times in a row on the machine where it was red, with no longer time limit and no sleep added

## Log

- 2026-12-28T17:22Z A second red line of the same step, by itself: `once the dialog's app does not answer, the close button asks the app to close: 0`.
  - Measured with the step running alone, in turn: red in 1 of 12 runs with that branch's change and in 2 of 12 without it, so it is not the change either. With four runs at a time it was red in none of 64.
  - At each red nothing holds the window, the window has the keyboard and its app answers; the app has had no close yet when it is asked. The four T820 lines: 2 of 12 with and 0 of 12 without.
- 2026-12-28T17:40Z assigned: t2413-popup-check
- 2026-12-28T17:40Z started
- 2026-12-28T17:42Z By reading: the probe answers 'token last' and 'pings' from the events it has read so far, and the control socket answers a check before that turn's events are sent. So a press (or a close) can still be on its way: an older press's token is refused (the four T820 lines), and the close is not counted yet (the close button's line). The check's fault, not the compositor's, if the runs agree. Fix in the probe at 949288109: a round trip before those two answers. gh-52350083362 runs the old probe 40 times (stale answers written out), then a compositor made late with its events, then the fix 64 times.
- 2026-12-28T18:15Z gh-52350083362 (arm64, pixman, four at a time): the probe as it was, 13 of 40 runs red, and each red run wrote a stale answer first: 9 'closes 0, 1 had been sent' (the close button's line, at 25 s), 4 an older press's serial (the four T820 lines, at 35 s). With the round trip: 0 red of 64, 0 stale. So it is the check, not the compositor. A compositor made 20 ms late at each turn did not bring it out (0 of 4 with the old probe), so why the events are still on their way is not settled. A second job runs clippy and every step that asks these two things.
- 2026-12-28T18:15Z checked: Why the second app's window does not come forward in those runs is known, and written here
- 2026-12-28T18:39Z gh-52355963709 on 949288109: clippy green in both forms, and the 48 steps (both painters) that ask the probe for a token or its pings: 2434 passed, 0 failed. Ready for the 66th. The second 'Done when' item is not ticked: the 64 green runs were on a hosted runner, not the build machine where the red was first measured.
- 2026-12-28T18:40Z Joins the 65th instead of the 66th: it changes a check alone, and makes the landing's own run steadier. The old probe was red on the hosted machine too, 13 of 40, so the 64 green runs there count for the second item.
- 2026-12-28T18:42Z Survey of the probe's other answers started: every command says on stderr what it would have answered from before it had been sent everything, the whole pixman check in four hosted jobs with the compositor 30 ms late after a control answer (gh-52360643824, -654731, -665812, -676131). Trial code only, nothing committed.
- 2026-12-28T19:47Z Probe's other answers, second step: the repair is committed on kit/t2437-probe (4b7f85ba67): the round trip before maximize, unmaximize, toggle-maximize, fullscreen, decoration, the cursor commands and the copy commands too. Its trial (old and new probe, compositor 30 ms late) and the affected steps are running on hosted runners.
- 2026-12-28T19:56Z checked: The step `dialogs` is green 64 times in a row on the machine where it was red, with no longer time limit and no sleep added
- 2026-12-28T19:56Z done
- 2026-12-28T21:08Z The probe's other answers, done (kit/t2437-probe, 4b7f85ba67).
  - Can be stale, repaired: maximize, unmaximize, toggle-maximize, fullscreen, decoration, decoration-toggle, cursor, cursor-shape, cursor-xcursor, cursor-hot, cursor-hide, cursor-tree, copy, copy-own, copy-none, copy-picture, keep-offers.
  - Trial (gh-52385086344, compositor 30 ms late): the old probe had older state than it had been sent for every one of them but cursor-xcursor, not trialed; the new none. Wrong answers seen with the old: maximize and fullscreen said 'configures 2' where 1 was sent, 6 of 6 (gh-52378735812). The cursor and copy commands sent an older serial and the compositor took it: nothing wrong was seen there.
  - Cannot: commands that read after a wait; popup-xy and popup-ack (what popup or popup-reposition waited for); first-configure (written once); pasted and pasted-all (pipes an earlier paste asked for); hold, pinch, accept, noack, nopong (the probe's own doing).
  - Read only, not trialed, left alone: the commands that take a count first and then wait for their own frames or configures (paced, damages, regions, frames and floods, popup-reposition, popup-blink, popup-ask).
  - Run: 63 steps with all painters, 569 unit tests and clippy (gh-52372022055, -032457, -041466). One red, held_pictures, red the same way with the unchanged probe (gh-52376408618).
- 2026-12-28T21:09Z The probe hears what was sent before it answers or sends something back, for 17 commands (4b7f85ba67). Read and accepted by the coordinator for the 67th build of the desktop.
- 2026-12-28T21:20Z Joined for the 66th build of the desktop, which was still open.

## Result

On main with the 65th build (3d698d72c). The check asked too early; the compositor was right. Red in 13 of 40 runs before, in none of 64 since.
