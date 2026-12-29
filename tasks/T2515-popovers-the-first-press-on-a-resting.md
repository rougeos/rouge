---
id: T2515
title: Popovers: the first press on a resting window is shown one frame later
status: queued
owner: t2418-web-door
area: kit
created: 2026-12-29
updated: 2026-12-29T02:20Z
---

## Goal

A press on a window that has been at rest shows its popover about 16 ms later than one made right after a frame: on the hosted arm64 runner, drawing in software, about 24 ms against 8 with a text field, 20 against 4 without. The same in the 66th and 67th builds (gh-52427279164).

A person presses on a resting window most of the time, so if every first press waits for a frame, it is worth a repair.

kit-coordinator, 2026-12-29: find first where the wait is (our program, the renderer or the compositor), and whether it is so with a graphics card too; measure on a hosted runner and by the compositor's own times, no real machine; tell the coordinator before building anything.

## Done when

- [ ] Which part waits is measured, on a hosted runner, by the compositor's own times too
- [ ] Whether a graphics card (or its stand-in on a runner) does the same is said, or that it could not be measured
- [ ] kit-coordinator is told before anything is built
