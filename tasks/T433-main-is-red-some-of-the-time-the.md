---
id: T433
title: Main is red some of the time: the animated number's burst check
status: in-progress
owner: framework agent
area: kit
created: 2026-12-22
updated: 2026-12-22T05:10Z
---

## Goal

Main's framework run is red on one check that fails some of the time: animated-number.burst.never-blank.

Seen twice on 2026-12-22: main's run 50969466874 (arm64, least ink 0.069, three frames in a row with a place under 0.2) and a branch's run on x86_64 (0.071). Other runs of the same hour pass it, and on some the check stands aside as unjudged (a loaded machine).

In the failing case the stream was drawn every 18.9 ms with a place's rolls 101 ms apart: just inside what the check accepts as a fair machine. So either the control really leaves a place nearly blank for about 57 ms when frames come a little late, which a person would see, or the check's bounds for a fair machine are a hair too wide.

A check that fails main some of the time is a fault either way: it hides the next real failure.

## Done when

- [ ] The cause named with a measurement: the control's fault under late frames, or the check's bound; reproduced on the remote machine, not guessed.
- [ ] Fixed where the fault is (the control, failing first; or the bound, with the readings that justify it), and the check passed 20 times in a row under the load that failed it.
- [ ] Checked by the coordinator and on main; main's run green.

## Log

- 2026-12-22T04:42Z started
- 2026-12-22T04:59Z The likely cause was already written down: T349, from the animated number's own design round. The queue counts its wait in app time; on a machine that draws late each roll has barely begun when the next replaces it. The check's stand-aside rule for a loaded machine was the stopgap, and the two failures fell just inside its bound. The framework agent confirms it with one measurement and fixes it as T349 (the wait counted from the drawn frame), or sends a stopgap on the bound first if that is more than a day.
- 2026-12-22T05:00Z Cause measured on the remote machine (burst part alone, every frame recorded, 0 to 24 busy processes on 18 CPUs): candidate (a), as T349 describes.
  - The drawn wait between a place's rolls falls short of the queue's 120 ms by the commit-to-screen delay: median 107 ms unloaded, 105 ms at 14 busy; almost no hand-over reaches 120 ms drawn.
  - The incoming digit's opacity at the hand-over, by drawn wait: 90 to 100 ms, 0.21; 100 to 110, 0.38; 110 to 120, 0.47; 120 and over, 0.55.
  - At 18 busy processes, places fall to 0.0 to 0.14 ink for 2 to 12 frames; the check stands these aside as unjudged today.
  - Main's arm64 failure has the same shape: the incoming digit at 0.21 opacity, replaced by one at 0.
  - Fix: T349's, in the control, on this branch (the core's presented notice already exists).
- 2026-12-22T05:10Z Fix: the queue counts its wait from when the roll before is on screen (T349), from the core's presented notice; a check of the remote machine at a full load (18 busy processes on 18 CPUs):
  - Before: a place's rolls drawn 1 to 103 ms apart at the closest, places at 0.0 to 0.14 ink.
  - After: drawn 129 to 144 ms apart at the closest under every load; of 32 burst runs at full load, one dipped (0.03 ink), with the screen frozen 105 ms in the middle of a roll.
  - The never-blank check now judged on any machine (no timing precondition); running it on the control before the fix, then 20 times on the fix.
