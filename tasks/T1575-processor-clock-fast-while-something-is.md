---
id: T1575
title: Processor clock: fast while something is drawn
status: in-progress
owner: t274-smooth
area: os
created: 2026-12-26
updated: 2026-12-26T03:00Z
parent: T274
---

## Goal

While something is drawn, the processor runs fast; at rest it saves power as today.

A drawing thread works for a millisecond or two and then waits for the next frame. The processor takes that for little work and lowers its clock, so each frame takes longer than it has to.

Read on the test PC on 2026-12-26 with real app frames: with the processor told to lean to speed, the slow frames of a scroll and of a list that rebuilds itself become clearly shorter, and all fit 120 a second. It costs some power all the time, so it is not simply switched on.

Three ways to compare:
- The thread asks for speed itself, as it does on the Mac (T1513, T1519). It needs a kernel option, and on PCs a clock that follows the request: today's PC driver does not hear it.
- A small service of the system leans to speed while the desktop says that something moves.
- Always leaning to speed when plugged in.

## Done when

- [x] The three ways are compared on the test PC: frame times, power at rest and in use
- [ ] One is chosen, with what it does on battery and on processors of other makers
- [ ] It is in the image, and a check fails if a drawing thread's request is not heard
- [ ] The power mode a person picks still means what it says

## Log

- 2026-12-26T02:00Z started
- 2026-12-26T02:00Z Reading done; the page and a trial script are in build/t1575 (local).
  - A request is not heard by the clock in the active mode of either PC driver; it is in passive or guided mode, and on aarch64 as it is.
  - power-profiles-daemon 0.30 gives up on a passive Intel driver and does nothing outside AMD's active mode, so the first way needs it patched.
  - Lean: a small service that leans to speed while the desktop says something moves; UCLAMP in the generic kernel in any case.
  - base/clock has the kernel option as a local commit, not pushed; it waits for base/next-1226.
  - The trial is rehearsed in a VM against a made-up /sys, not run on the test PC.
- 2026-12-26T02:00Z assigned: t274-smooth
- 2026-12-26T02:33Z The trial ran on the test PC, and the third way is chosen, in a small form: in the balanced mode and on mains the processor leans to speed all the time.
  - It is the best of the settings for frames in every scene, and at rest it draws the same as today within the spread. In use it takes a little more.
  - So the desktop does not have to say when something moves, and no service with a socket is built. On battery and in the other modes nothing changes.
  - The thread's own request stays for aarch64 and for the choice of a fast core (T1519).
  - Next: a small unit that does this, its tests, and a longer reading of the power with a film playing.
- 2026-12-26T02:33Z checked: The three ways are compared on the test PC: frame times, power at rest and in use
- 2026-12-26T02:40Z base/lean built, local: the daemon has no setting for the values it writes, so a small program of ours (rouge-lean).
  - Twelve tests over a made-up /sys and daemon pass; with the real daemon and the shipped unit in a VM it does what it should.
  - Not pushed. A privileged program: two outside readings are due before merge.
- 2026-12-26T02:47Z base/lean is ready to read (local commit, not pushed). The trial script for the test PC is in build/t1575/, rehearsed in a VM without the film.
  - Unchecked: the image build of the element, the VM test line in a full run, the film on a real screen.
- 2026-12-26T02:47Z Built on base/lean (local): one small program beside power-profiles-daemon, and its unit. Read whole by the coordinator.
  - In the balanced mode on mains it writes "performance" where it finds the daemon's own value. In every other case it writes nothing; stopped, it puts the daemon's value back.
  - It has no name on the bus and no socket, and does not run on a computer whose processor takes no such preference.
  - Twelve tests over a made-up processor and a made-up daemon pass.
  - A longer reading on the test PC is running: at rest, and with a film playing.
  - Left: the image build, the check in a virtual machine, both outside readings.
- 2026-12-26T02:56Z Correction: the lean does cost something at rest. A longer reading (a minute each, in turn, twice) shows it clearly; the first trial's short reading had hidden it. With a film playing it costs a little more again.
  - The program itself does what it should, and the value is in place well under half a second after a change of mode.
  - It is not pushed yet. Values between today's and the strongest are tried next: the aim is most of the gain in the frames at little cost at rest.
  - If none does it, the lean holds only while the desktop says that something moves.
- 2026-12-26T03:00Z Values between: kernel source read, two trial scripts written in build/t1575/ and rehearsed in a VM (rest in full, frames without the app).
  - base/lean unchanged until the coordinator chooses.
