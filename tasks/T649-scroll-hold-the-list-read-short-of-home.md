---
id: T649
title: Scroll hold: the list read short of home after the lift, once on a hosted runner
status: in-progress
owner: t369-scroll
area: kit
created: 2026-12-23
updated: 2026-12-23T06:37Z
---

## Goal

The check hold.edge.home failed once on a hosted runner (kit run 51261832421, behaviour-2 on arm64, on a branch that changes nothing in scrolling): after two fingers rested on a list pulled past its top and were lifted, the list was read at 10.3 points from home instead of 0. The line before it passed (held at 11.4, still 0.4 s later).

The same check passed in the three runs read before it that night, and in the run of the larger tree that holds the same code.

To find out: whether the list really stopped short of home after the lift (a fault in the spring's restart, which a person would see), or whether the check read it while it was still on its way on a loaded machine (a fault of the check, which must then wait for a signal and not for stillness).

No bound is loosened and no sleep is added as the fix.

## Done when

- [ ] The cause named with a measurement: pinned runs at 2 and 4 CPUs that reproduce it or show how often it happens
- [ ] The fault fixed where it is, a run read, landed

## Log

- 2026-12-23T06:37Z started
- 2026-12-23T06:37Z Started. What the failed run's own log says (kit run 51261832421, behaviour-2 on arm64): the line before it was printed 31 ms earlier, with the list held at 11.4 points; the check then read 10.3.
  - So the list had moved 1.1 points of its 11.4 when it was read, and the read came within 31 ms of the lift. The check asks the app whether it is idle right after sending the lift. A held stretch is still, so an app that has not yet taken the lift in answers yes.
  - That is a reading of one log, not the cause proved. Next: 80 tries a round, pinned to 2 and to 4 processors, with where the list goes in the 1.5 s after the lift (in the remote job of T479's second round).
