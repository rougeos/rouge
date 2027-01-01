---
id: T2279
title: Idle: what of ours wakes a computer that does nothing
status: in-progress
owner: agent-idle-wakes
area: os
created: 2026-12-28
updated: 2027-01-01T12:04Z
blocked: On main with the seventeenth joint branch: the four programs no longer look for folders that are not there, and a test counts it. Left: one reading of an idle test PC with a person signed in.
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
- [x] No service of ours wakes by a clock more often than once a minute when nothing changed, but for those that keep a promise by it (memory running out, the disk filling, a service that hangs): each is written down with its reason
- [x] A test on an image counts the wakes of our services over a quiet minute and turns red when one of them goes over its limit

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
- 2026-12-28T02:30Z Both outside readings of the sound protection's idle wait are in: no danger to the speaker, no start or stop that is missed.
  - One thing changes: it looks once a minute all the same, in case the kernel ever drops the sound card's word.
  - Three of its tests are made stricter. Then it is ready for the seventeenth.
- 2026-12-28T02:39Z Stage 3: the trace ran on the test PC. Work on branch base/idle-wakes: the four-second wakes of GLib's folder watches, then the sign-of-life timers.
- 2026-12-28T02:39Z The trace on the test PC is read.
  - NetworkManager, polkit, udisks and fwupd each wake every four seconds, because the library they use looks again and again for a folder that is not there. For NetworkManager it is proven: with the folder made, the wakes stop.
  - The repair is a few empty folders in the image, and a check that sees it when the wakes come back.
  - What the desktop's side can do about its own part is told to it.
- 2026-12-28T02:51Z Red run of the new check IW1 pushed (91903460e, run 52212471387, on the image without the folders).
- 2026-12-28T03:20Z Folders (tmpfiles and one in /usr) and the timer for the sign of life are committed locally; push follows the red run. Portal check and both crates' tests passed on a build machine.
- 2026-12-28T04:20Z Red run 52212471387 (91903460e): IW1 fails as it should; polkit, NetworkManager, udisks2 and fwupd each wake on the 4 s timer, and the folders are named missing.
  - Green run started: 52223336737 (111a52e48).
  - Wi-Fi scans with nothing connected: NetworkManager's own interval, from 3 s, half again each time, at most 120 s; no setting of NetworkManager's lengthens it; not changed.
- 2026-12-28T04:55Z Green run 52223336737 (111a52e48): IW1 passes; all folders there and root's, none of the four wakes on the 4 s timer. Ready for the coordinator's review; for the seventeenth.
- 2026-12-28T06:32Z blocked: Built and in the seventeenth joint branch. Waits for that branch's run on an image, then it lands.
- 2026-12-28T13:56Z checked: No service of ours wakes by a clock more often than once a minute when nothing changed, but for those that keep a promise by it (memory running out, the disk filling, a service that hangs): each is written down with its reason
- 2026-12-28T13:56Z checked: A test on an image counts the wakes of our services over a quiet minute and turns red when one of them goes over its limit
- 2026-12-28T13:56Z blocked: On main with the seventeenth joint branch: the four programs no longer look for folders that are not there, and a test counts it. Left: one reading of an idle test PC with a person signed in.
- 2027-01-01T12:04Z assigned: agent-idle-wakes
- 2027-01-01T12:04Z started
- 2027-01-01T12:04Z Measured at rest with a person signed in, image 39: on the M1 Air by the Mac work, on the test PC by the coordinator. Wakes a minute:
  - rouge-permissions: 180 on both. This is new and has no reason written down.
  - rouge-person-net: 88 for each person on the Air; the program that joins a person's programs to the network (pasta): 212 to 228 there, 126 on the PC.
  - rouge-accounts 92 on the Air, rouge-memory 60 on both, rouge-idle-guard 36 on the PC.
  - The light sensor's program: 108 on the Air, and it tells the bus of a change about every second in a still room.
