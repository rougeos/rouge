---
id: T1513
title: Compositor: its drawing thread is not left on a slow core while something moves
status: done
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-25T09:13Z
---

## Goal

While something moves on the screen the compositor draws on a core that is fast enough for it.

A processor with slow and fast cores puts a thread that has had little to do on a slow one, at a low speed. The compositor is such a thread: it rests until somebody moves something, and then has to be quick at once. On the laptop it was seen there during a slow drag.

The specification of the guarantees asks for a real-time priority for this thread. The service that would grant it is not in the image, and the compositor does not ask.

First a reading, then the choice: there are ways that need no service.

## Done when

- [x] Measured on the laptop with one build: a frame's time with the drawing thread where the system puts it, on a fast core, and with the least speed asked for
- [x] A rule is chosen from that reading, with what it costs at rest, and is built or it is said why not
- [x] The guarantees' text on the compositor's priority says what is really there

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
- 2026-12-25T05:18Z The rule is chosen: one fixed request, made once as the compositor starts, for the thread that draws and for nothing else.
  - It asks for half the fastest core's speed. The readings showed the whole gain of a fast core in a drag, no cost at rest that could be measured, and next to none with something small moving all the time. So it is not switched on and off with a drag.
  - Other threads and the programs the compositor starts do not inherit it. It needs no privilege. A kernel without the option refuses, which the log says once.
  - Built as `kit/t1513-speed` (ab09d048c) on the fifteenth joint tree, with a check of its own and the guarantees' text put right (specs 32 and 34).
- 2026-12-25T05:18Z checked: The guarantees' text on the compositor's priority says what is really there
- 2026-12-25T05:34Z The desktop run of the first version (51730811211) was red in one check on both processor types, by this change's own fault.
  - When the compositor refuses its options, the refusal must be the first thing in its log. The request for a fast core was made before that, with a line of its own.
  - The request now comes right after the refusal, still before the first thread. The step `speed` itself passed.
  - The coordinator had tried only the new step before the push, and not the whole check. A new whole run is started (kit/joint-o1).
- 2026-12-25T05:52Z checked: A rule is chosen from that reading, with what it costs at rest, and is built or it is said why not
- 2026-12-25T05:52Z done
- 2026-12-25T05:52Z Correction to the result: this area's commit is 8075b1da2 (the compositor asks for a fast core). 2342b0e4f, named there, is the Mac area's, which lets a program ask its kernel for one.
- 2026-12-25T09:13Z Read on the laptop with main's own image (9ce7eb480) and nothing set from outside: the compositor's log says that the request was taken, only the thread that draws has it, and a drag after ten seconds of rest keeps practically the full rate from its first second.

## Result

On main in 2342b0e4f: the thread that draws asks the kernel, once at its start, not to run it slower than half the fastest core's speed. No other thread and no program it starts has the request; kit run 51730465945 and desktop run 51732877608, read job by job.
At rest it costs nothing, since a thread that waits asks for nothing. Its effect was read on the laptop with a trial, not yet with this build. Where the kernel does not take the request, the log says so and nothing else changes. A priority of real time stays open, and would be measured first.
