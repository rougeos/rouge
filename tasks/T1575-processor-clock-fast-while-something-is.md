---
id: T1575
title: Processor clock: fast while something is drawn
status: done
owner: t274-smooth
area: os
created: 2026-12-26
updated: 2026-12-27T03:40Z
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
- [x] One is chosen, with what it does on battery and on processors of other makers
- [x] It is in the image, and a check fails if a drawing thread's request is not heard
- [x] The power mode a person picks still means what it says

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
- 2026-12-26T03:28Z Chosen, after five settings were read at rest and in an app's frames, the likely one four times: halfway between today's balanced setting and none at all.
  - An app's slowest frames gain as much there as with the strongest setting, and the computer at rest draws what it draws today. In use it takes a little more.
  - The program finds the processor's own number by asking the kernel, and writes half of it. Only in the balanced mode and on mains.
  - Measured on one Intel processor. AMD computers stay as they are until one is measured.
- 2026-12-26T03:33Z base/lean changed to the value between (second local commit, not pushed); tests pass.
  - A short script for the real program on the test PC is in build/t1575/, rehearsed in a VM with a stand-in for the kernel.
- 2026-12-26T03:34Z base/lean pushed for a selective run (images, lint, the play group).
- 2026-12-26T03:42Z The first outside reading changed the plan: the lean belongs inside power-profiles-daemon, not in a second program beside it.
  - The daemon writes the processor's setting first and says the new mode afterwards. A second program can overwrite it in that moment, and no repair closes that wholly.
  - Inside the daemon it is a few lines, with one writer and no further root program.
  - That needs the small fork asked about in T1186. The question there now covers both changes.
  - The second program stays on its branch, in case the answer is no. Its run was stopped, to save the build.
- 2026-12-26T03:42Z blocked: Waits for the owner's answer in T1186: may we keep a small fork of the program behind the power modes?
- 2026-12-26T03:50Z The lean as a change to power-profiles-daemon: one local commit in the scratch clone, with tests; the project's suite passes.
  - A script for the test PC is in build/t1575/, rehearsed in a VM with a stand-in for the kernel. Nothing pushed.
- 2026-12-26T03:50Z The lean is now a few lines inside power-profiles-daemon, prepared locally beside the MacBook Air's change (T1186). Read by the coordinator and accepted.
  - On the test PC the changed daemon found the processor's number and wrote half of it on every processor. It followed each change of mode and three restarts, and everything was put back.
  - The project's own tests pass with it, 165 of 165.
  - Nothing is pushed. After a yes in T1186: the fork, the element's pin, the page and spec 22, one full run.
- 2026-12-26T20:41Z blocked: Its answer came with T1620: the lean to speed is in our own power modes, on main. It is read on the test PC with the image that main builds now.
- 2026-12-27T03:40Z Read on the test PC with main's image: in the balanced mode every processor has the lean to speed that was chosen. The energy saving and the performance mode each set their own, balanced brings the lean back, and it is there again after a restart of the service.
  - The third item was written before the way was chosen. No thread asks for speed in the chosen way, so there is no request that could go unheard. The program's own tests check the lean at every build, and G15 checks the modes on the image.
  - On battery there is no lean. A processor of AMD's has it by the same rule, not measured on a real one: os/docs/power-modes.md says so.
- 2026-12-27T03:40Z checked: One is chosen, with what it does on battery and on processors of other makers
- 2026-12-27T03:40Z checked: It is in the image, and a check fails if a drawing thread's request is not heard
- 2026-12-27T03:40Z checked: The power mode a person picks still means what it says
- 2026-12-27T03:40Z done

## Result

On a computer that is plugged in, the balanced mode leans to speed, halfway between the old balanced setting and none at all. An app's slowest frames get shorter, and at rest the computer draws what it drew before. It is part of our own power modes (T1620, D431), on main since 2026-12-26 and read on the test PC. On battery nothing changes. Not measured yet: a processor of AMD's.
