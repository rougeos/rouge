---
id: T649
title: Scroll hold: the list read short of home after the lift, once on a hosted runner
status: queued
owner: t369-scroll
area: kit
created: 2026-12-23
updated: 2026-12-23T06:27Z
---

## Goal

The check hold.edge.home failed once on a hosted runner (kit run 51261832421, behaviour-2 on arm64, on a branch that changes nothing in scrolling): after two fingers rested on a list pulled past its top and were lifted, the list was read at 10.3 points from home instead of 0. The line before it passed (held at 11.4, still 0.4 s later).

The same check passed in the three runs read before it that night, and in the run of the larger tree that holds the same code.

To find out: whether the list really stopped short of home after the lift (a fault in the spring's restart, which a person would see), or whether the check read it while it was still on its way on a loaded machine (a fault of the check, which must then wait for a signal and not for stillness).

No bound is loosened and no sleep is added as the fix.

## Done when

- [ ] The cause named with a measurement: pinned runs at 2 and 4 CPUs that reproduce it or show how often it happens
- [ ] The fault fixed where it is, a run read, landed
