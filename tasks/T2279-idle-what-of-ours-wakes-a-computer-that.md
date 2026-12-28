---
id: T2279
title: Idle: what of ours wakes a computer that does nothing
status: in-progress
owner: t2279-idle-wakes
area: os
created: 2026-12-28
updated: 2026-12-28T02:22Z
parent: T2274
---

## Goal

A computer that is on and does nothing sleeps between the few things that have to happen: each service of ours waits for an event, and none looks at a clock when nothing changed.

A first look on the laptop (T2274) shows several services of the base waking a processor many times a minute with nobody at the computer. Each wake keeps the processor from its deepest rest, and on a battery that is time.

To look at, by what the code does today:
- the memory guard looks once a second, also when no memory is short; the kernel can tell it instead;
- the account service looks every five seconds how much room the disk has, also when nothing was written;
- the secret store wakes every five seconds;
- systemd's own memory program looks several times a second, beside our guard: whether both are needed;
- the system bus carries many messages while nothing happens: who sends them.

Nothing may get slower or less safe by it: what the memory guard and the account service promise stays, with their tests.

## Done when

- [ ] Each wake of a service of the base on an idle computer has a named reason, measured with a person signed in, on the test PC and on the laptop
- [ ] No service of ours wakes by a clock more often than once a minute when nothing changed, but for those that keep a promise by it (memory running out, the disk filling, a service that hangs): each is written down with its reason
- [ ] A test on an image counts the wakes of our services over a quiet minute and turns red when one of them goes over its limit

## Log

- 2026-12-28T02:09Z assigned: t2279-idle-wakes
- 2026-12-28T02:09Z started
- 2026-12-28T02:09Z Stage 1: reading the code for what wakes each program; no build, no run.
- 2026-12-28T02:12Z Stage 1 done (reading only, nothing built or changed): notes are in the untracked build folder. Three services wake by their watchdog sign; a change that keeps the limit is proposed. systemd-oomd stays while pausing is off. Several causes of other programs are still unmeasured.
- 2026-12-28T02:12Z reworded item 2 of 'Done when'; it was: No service of ours wakes by a clock more often than once a minute when nothing changed, or its exception is written down with the reason
- 2026-12-28T02:16Z Stage 2: trace script for the test PC is written; its flow and its cleanup tried on a build machine. Unit names per process could not be tried there.
- 2026-12-28T02:22Z The reading of our own services is done:
  - Most wakes that keep a promise stay as they are: the guard for memory, the one for a full disk, the sign that a service is alive.
  - The Mac's sound protection no longer looks once a second while nothing plays; it waits for the sound card's own word. Read and right, in both outside readings now, for the seventeenth.
  - For the programs that are not ours the cause is not in our files. A trace that says who wakes whom is ready for the test PC, with the next image.
