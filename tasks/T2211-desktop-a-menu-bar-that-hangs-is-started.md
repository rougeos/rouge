---
id: T2211
title: Desktop: a menu bar that hangs is started again
status: in-progress
owner: t2211-hung-bar
area: kit
created: 2026-12-27
updated: 2026-12-27T22:50Z
---

## Goal

If the desktop's own program crashes it comes back. If it hangs, the menu bar, the launcher and the notifications stay stuck until the person signs out.

The step is written and not built: `kit/docs/proposals/desktop-program.md`, "The order", step 4.

## Done when

- [ ] A desktop's program whose drawing thread has not answered for a set time is ended and started again, and the menu bar and launcher are back; the time is measured and written down
- [ ] Never while it works: a slow start, a sleep, a debugger's stop and a loaded computer end nothing
- [ ] A check that stops the thread, seen failing first

## Log

- 2026-12-27T22:34Z started
- 2026-12-27T22:34Z assigned: t2211-hung-bar
- 2026-12-27T22:34Z started
- 2026-12-27T22:49Z Plan answered by kit-coordinator: measure first. Probe at 5c355f4c8 (temporary); hosted jobs gh-52183633397 (arm64) and gh-52183644149 (x86_64) started.
- 2026-12-27T22:50Z Plan accepted: the program watches itself with one small thread that needs none of its locks, asks once in ten seconds at rest, and ends the program when nothing answers. The two limits are measured first, on both processor types.
