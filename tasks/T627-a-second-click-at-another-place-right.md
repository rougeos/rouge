---
id: T627
title: A second click at another place, right after the first, is lost about once in 300
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T06:35Z
---

## Goal

Found beside T596, on main too: when two clicks at two different places reach an app in one burst (move A, click, move B, click, nothing between them), the second click is lost about once in 300 bursts. Never when the two are 50 ms apart, never the first click; at 2 and at 4 CPUs.

It is not the test tool's pipe: the whole burst is one write, read the same by the old tool and the fixed one.

Two suspects, neither proven. The app's side: the second motion and press reach the app while it still handles the first click, and the press is hit-tested at the old place (the area of T444). Or the tool: its two clicks carry the same millisecond and no frame between them, which a double-click rule could read as one.

It matters if it is ours: a person's quick second click somewhere else must never be dropped.

## Done when

- [ ] A lost try caught with the app's input trace: whether the second press reached the app, and where it was hit-tested
- [ ] The side named. If ours: fixed, with the burst as a check that passes 3,000 of 3,000. If the tool's: the tool sends what a real device would, and the check's text says so

## Log

- 2026-12-23T06:31Z Plan for the measurement sent to the coordinator (not started: no job until the train with T596 has landed).
  - A third suspect from reading: the check reads too early, and the click is late, not lost. Idle knows only input that has reached the window, and gives up after three passes. Not proven.
  - Each burst is followed through the tool's and the app's Wayland logs, the window's button record and the test bundle's handlers, then the state is read again for 2 s: the first step without the second click names the side.
  - Correction: "never when 50 ms apart" rests on about 600 bursts, too few to say never at 1 in 300. The gap-0 rate is 4 of 1,200.
- 2026-12-23T06:35Z The coordinator's answer to the plan: go, once the train has landed.
  - The 3,000 of 3,000 is a landing proof on the build machine, seen to fail before the fix and to pass after; the shard's 15 tries stay.
  - If the click is late and not lost, the fault is in the check's wait: it must know of input still on its way, never a longer sleep.
  - If the long run ends with no wrong read, that is reported and the work stops there.
  - Waiting for the train; the measurement script is written meanwhile, no job started.
