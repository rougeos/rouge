---
id: T2515
title: Popovers: the first press on a resting window is shown one frame later
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T05:33Z
---

## Goal

A press on a window that has been at rest shows its popover about 16 ms later than one made right after a frame: on the hosted arm64 runner, drawing in software, about 24 ms against 8 with a text field, 20 against 4 without. The same in the 66th and 67th builds (gh-52427279164).

A person presses on a resting window most of the time, so if every first press waits for a frame, it is worth a repair.

kit-coordinator, 2026-12-29: find first where the wait is (our program, the renderer or the compositor), and whether it is so with a graphics card too; measure on a hosted runner and by the compositor's own times, no real machine; tell the coordinator before building anything.

## Done when

- [x] Which part waits is measured, on a hosted runner, by the compositor's own times too
- [x] Whether a graphics card (or its stand-in on a runner) does the same is said, or that it could not be measured
- [x] kit-coordinator is told before anything is built

## Log

- 2026-12-29T02:59Z Where the wait is (hosted arm64, headless compositor, software; gh-52432386190, 52433367172, 52434482860, 52435441154, 52436490381).
  - A press reaches the app. The compositor at once draws a pass of its own (456 px damaged, by its size probably the pointer). About 1 ms later the app commits the button's pressed look: too late for that pass, so it waits for the next refresh (15.9 ms).
  - The app does not run the popover's view until that frame callback comes; then the popover is out within a few ms. So the wait is one refresh, between the compositor's pacing and the renderer's, not in the app's JavaScript (JavaScript's own time not timed separately).
  - The same with the pointer already resting on the button (no motion): 20.0 against 20.1 ms without a field, 24.7 against 24.9 with.
  - Taking out the compositor's holding back of a pass after an empty one changes nothing here (19.9 both).
  - With the app drawing on the runner's software stand-in for a card: rested 23.4 / 28.1 ms. A real card and a real screen: not measured.
- 2026-12-29T02:59Z checked: Which part waits is measured, on a hosted runner, by the compositor's own times too
- 2026-12-29T02:59Z checked: Whether a graphics card (or its stand-in on a runner) does the same is said, or that it could not be measured
- 2026-12-29T02:59Z checked: kit-coordinator is told before anything is built
- 2026-12-29T03:00Z The way chosen by the coordinator: a press alone damages nothing, and a pass that put nothing on the screen uses up no refresh, so the app's answer is drawn at once. Apps still get no more than one frame callback a refresh. For the desktop's 70th build.
- 2026-12-29T03:00Z started
- 2026-12-29T03:00Z kit-coordinator: repair it in the compositor, a press alone damages nothing, and an empty pass uses up no refresh (#18026). Branch kit/t2515-press from kit/joint-69, for the 70th.
- 2026-12-29T04:17Z Change made: kit/t2515-press (compositor; joint-69 merged at 7179edd046). A pass that draws nothing no longer uses up a refresh: the first commit with damage after it is drawn at once.
  - Step press_at_rest, arm64, 4 runs green (gh-52441972732): at rest, from the app's commit to its frame callback 0.2 ms; 15.6 to 15.8 ms without the change (red). With every damaged commit drawn at once, a window that damages outside itself gets 924 callbacks a second (red). Asking and committing nothing: 60 a second, both ways.
  - Now running: the compositor's whole checks on arm64 and x86_64, and the popover's opening and the processor time at rest, with and without (gh-52447515840).
- 2026-12-29T04:24Z The piece is with the coordinator now: its author's session has ended, its runs go on, and the coordinator reads their results.
- 2026-12-29T04:50Z Green: a pop-up is on the screen 7.6 ms after the press, where it took 23 (without a field 3.8, where it took 19.4), and the processor rests as before. The desktop's run has four red lines, all of T111's old check, which the 69th build repaired.
- 2026-12-29T06:30Z assigned: kit-coordinator
- 2026-12-29T06:30Z Joined into kit/joint-70. What is left is the whole runs of that branch and its landing.
- 2026-12-30T05:33Z done

## Result

What an app draws in answer to the first press on a resting screen is shown at once. On main with the 70th build (a7f663bfc6).
