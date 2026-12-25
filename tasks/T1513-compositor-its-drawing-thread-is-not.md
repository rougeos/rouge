---
id: T1513
title: Compositor: its drawing thread is not left on a slow core while something moves
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T23:03Z
---

## Goal

While something moves on the screen the compositor draws on a core that is fast enough for it.

A processor with slow and fast cores puts a thread that has had little to do on a slow one, at a low speed. The compositor is such a thread: it rests until somebody moves something, and then has to be quick at once. On the laptop it was seen there during a slow drag.

The specification of the guarantees asks for a real-time priority for this thread. The service that would grant it is not in the image, and the compositor does not ask.

First a reading, then the choice: there are ways that need no service.

## Done when

- [x] Measured on the laptop with one build: a frame's time with the drawing thread where the system puts it, on a fast core, and with the least speed asked for
- [ ] A rule is chosen from that reading, with what it costs at rest, and is built or it is said why not
- [ ] The guarantees' text on the compositor's priority says what is really there

## Log

- 2026-12-24T22:50Z The laptop's kernel places threads by the power they need, and is built without the option that lets a thread ask for speed (CONFIG_UCLAMP_TASK). So one of the three ways to be read is not there today; the reading with the thread on the fast cores comes when the owner is not on the laptop.
- 2026-12-24T23:02Z From the base's side, after reading the kernel's source.
  - The option that lets a thread ask for speed goes into the Mac variant's kernel first, on that area's branch, and is measured there, power at rest included. The common kernel gets it only if that shows a gain, with its next change that is built anyway.
  - A real-time priority needs no service once the session's unit runs the compositor (T1317): one line in that unit lets it ask by itself.
- 2026-12-24T23:03Z checked: Measured on the laptop with one build: a frame's time with the drawing thread where the system puts it, on a fast core, and with the least speed asked for
- 2026-12-24T23:03Z Read on the laptop, one start, a translucent window as large as the owner's over an app that draws all the time.
  - Left to the system, the drawing thread stays on the slow cores at their lowest speed. On the fast cores a frame costs it about half as much.
  - With the build of tonight the screen's full rate is reached both ways, so the slow core alone does not explain the slow drag. The older build also made a new picture for each blur, which T1507 ended.
  - The way chosen: the laptop's kernel gets the option that lets a thread ask for speed, and the compositor asks for its drawing thread alone. Before that the Mac coordinator reads it once more, with the power it costs at rest.
  - A real-time priority, which the guarantees' text names, is for apps that keep every core busy. It comes after the session has its own system unit (T1317).
