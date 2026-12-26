---
id: T1039
title: Compositor: what is under the pointer is found once a motion, whatever the number of windows
status: done
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-24T02:25Z
---

## Goal

What is under the pointer is found by asking each window, from the top, for its place on the screen. Each answer is a search through the list of windows again, so the work grows with the square of their number.

Measured for T664 with 1,000 windows, headless, the compositor's processor time, its frames in it (`headless-check.py --only dialogs_cost`):

- a motion over a window with 1,000 others above or beside it: 3.4 to 5.9 ms;
- a motion over the desktop: 5.6 to 5.8 ms;
- a press and its release on a window under 1,000 of its dialogs: 6 to 8 ms, against 0.5 ms on the frontmost window.

With the windows a person has open it costs nothing that shows. It is work done at every motion, so it is worth making once.

The search is `surface_under` and what it calls in `src/decorations.rs`, and the library's `Space::element_location`. The library is not patched: the list of windows with their places is walked once instead.

## Done when

- [x] What is under the pointer is found in one walk through the windows, whatever their number.
- [x] The same figures measured again with 1,000 windows, before and after, on one machine.
- [x] The check's steps on presses, hovers, frames, popups and held windows are green with both painters.

## Log

- 2026-12-23T20:57Z How sure the cause is: the search in the search is read in the code (`window_hit` in src/decorations.rs asks `element_location` for each window, and that walks the list), and the figures fit it. It was not profiled: do that first.
- 2026-12-23T21:16Z started
- 2026-12-23T21:18Z The measurement runs on a hosted arm64 runner (gh-51440349553), on T664's branch at 5c93ae2e5, with 0, 10, 100 and 1,000 windows. A trial, nothing committed.
  - One scratch build does both: places searched in the library's list, as today, and places kept on each window. So before and after are the same program on the same machine.
  - It counts how often a place is asked for, and times the motion, the lookup and the frame apart.
  - Read so far: the library gives its windows without their places, so one walk is not possible without keeping the places ourselves.
  - The test's own motion command looks twice more for what is under the pointer. So the figures in the goal are higher than a real motion's.
- 2026-12-23T21:23Z First figures (gh-51440349553, arm64, pixman). The cause given in the goal holds only for very many windows.
  - One lookup takes 1 µs with one window, 10 µs with 10 more, 95 µs with 100 more, 2,500 µs with 1,000 more.
  - With the places kept on the windows it takes 10, 93 and 960 µs. So up to 100 windows the search for places costs nothing that can be measured; at 1,000 it is 60 % of the lookup.
  - What is left is about 1 µs a window: each one is asked in full, also when the pointer is far from it.
  - Places kept and places searched were the same at every step of the trial.
  - Next: what that microsecond is made of, and a trial that passes over a window whose box is not near the pointer.
- 2026-12-23T21:33Z The page is on kit/t1039-pointer-lookup at 006462173: desktop/compositor/docs/proposals/pointer-lookup.md. Second run: gh-51441374007.
  - Up to 100 windows the time goes into asking each window in full, about 1 µs or more each. Passing over windows whose box is not near makes a lookup about three times shorter at any number.
  - With 1,000 windows the search for places counts too. Both changes together: 4,390 µs down to 410.
  - With and without the box the answer was the same at 1,120 places over the screen, with plain windows and with dialogs.
  - Not measured: the OpenGL painter, x86_64, windows with popups or frames of ours, moved windows.
  - No product code. It waits for the coordinator's answer and for T664.
- 2026-12-23T21:55Z T664's repaired head is pushed (1140d3324). Its lookup is as measured but for a held window's branch, says its agent; the figures are taken again on what lands. Still waiting: the coordinator's choice of changes, and T664 in the tree.
- 2026-12-23T21:56Z The coordinator wants both changes, the box first, then the kept places as a commit of its own. Started, on T664's head 1140d3324. Its condition for the second: a check that a kept place is never stale after a move, a resize, a change of scale or mode, a raise, and a parent carried along with its dialogs.
- 2026-12-23T22:00Z The first change is written, at 8440a222b on kit/t1039-pointer-lookup: a window whose boxes are not near the pointer is passed over. The step pointer_lookup compares it with asking every window, over the whole output, after moves, resizes, modes, scales, popups and dialogs. Its run with eight deliberate faults is under way (gh-51448197654).
- 2026-12-23T22:06Z The second change is written, at 9fe0346aa: a window's place is kept on it, and the list can be changed only through one small type (src/placed.rs).
  - First run of the check: the quick lookup was right at each point. Four of its acts had not happened (two resizes, fullscreen and back), and the step said so; they are corrected.
  - Under way on hosted runners: the check with 13 deliberate faults (gh-51449264902); the figures of T664's head and of each change, both painters (gh-51449223762); 21 other steps with the kept places compared with the list at every pass (gh-51449278134).
  - Then the one full desktop run.
- 2026-12-23T22:22Z Both changes are built, on T664's head; the figures again (hosted, arm64, both painters)
  - One lookup over the desktop, today and now: 14 and 5 µs with 10 other windows, 145 and 49 with 100, 4,300 and 480 with 1,000.
  - A frame with 1,000 windows: 14.5 ms today, 7.2 now.
  - With 1,000 dialogs a motion, as the check counts it: 28 ms today, 2.3 now; all of them gone: 1,580 ms today, 290 now.
  - 21 other steps of the check pass with an assertion that every kept place equals the list's (runs 51449808664 and 51449818457).
  - The new step found no difference; three of its own presses landed on another window and are corrected (4b79b30c2). Its deliberate faults run now.
- 2026-12-23T22:43Z The check pointer_lookup is clean, and eleven of twelve faults put in on purpose are caught (runs 51452251043 and 51454901465)
  - Not caught: a place left on a window whose client is gone. The library has dropped that window by then, so the step cannot ask for it; that it is cleared is read in the code only.
  - The page has the new figures. The full desktop run on the final head is started.
- 2026-12-23T22:57Z checked: What is under the pointer is found in one walk through the windows, whatever their number.
- 2026-12-23T22:57Z checked: The same figures measured again with 1,000 windows, before and after, on one machine.
- 2026-12-23T22:57Z checked: The check's steps on presses, hovers, frames, popups and held windows are green with both painters.
- 2026-12-23T22:57Z Ready to land: kit/t1039-pointer-lookup at de064649e. The full desktop run on it is green (51455921809, arm64): all four parts of the compositor, the touchpad and the portal, no check failed
  - The new step took 9.9 s there.
  - Not measured: x86_64, and a real mouse on a real screen.
  - What is left of a frame's cost with 1,000 windows (7 ms) is not part of this task.
- 2026-12-24T02:25Z done

## Result

On main in 1d30d759b: what is under the pointer is found in one walk, 14 to 5 µs with 10 windows, 4,290 to 480 with 1,000; kit run 51486420154 and desktop run 51480052883, read job by job (Linux arm64 and macOS).
