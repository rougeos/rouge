---
id: T3195
title: Touchpad 5a: the compositor gives each device to one reader, with a way back
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T11:27Z
parent: T3194
---

## Goal

The compositor opens every input device once and gives it to one owner: the stock input library, or our own touchpad reader.

- The stock library moves to its path backend, and the compositor follows the devices itself
- Our reader turns the kernel's events into whole frames, the same form as a recorded trace
- A touchpad goes back to the stock library at once, by a command or by itself after a fault

Design: desktop/compositor/docs/proposals/touchpad.md, sections 6.1 and 10.2. What the frames become is T3194's other pieces.

## Done when

- [ ] libinput runs on its path backend with every device as before, hot-plug, pause, sleep and a switch of terminal included, by checks on both processors
- [ ] A touchpad of the chosen class can be handed to our reader and back while the session runs, with every contact, button, glide and gesture ended first
- [ ] A fault of the reader hands the touchpad back by itself, with one line in the journal
- [ ] Off unless switched on: with no switch, nothing differs from today

## Log

- 2027-01-02T07:22Z started
- 2027-01-02T07:26Z Step 1 committed and pushed to kit/t3195-pad-reader (the path backend, with a check against the library's own udev backend on a virtual card). Running it on hosted runners, arm64 and x86_64. Scope change noted: every capable touchpad, built in or not, each on its own.
- 2027-01-02T07:27Z Coordinator: the class is now every touchpad with the capabilities, external ones too (D284). Several at once, each with its own hand-over and its own fault.
- 2027-01-02T07:35Z Steps 2 to 4 pushed (one owner per device, our reader, every capable pad on its own, control socket switch), with their check. Step 1's own commit missed a struct field (fixed in a second commit: land the two together). First full results pending.
- 2027-01-02T07:35Z Waiting on four hosted runs (step 1 and all steps, both processors).
- 2027-01-02T08:09Z First full virtual-card checks: the reader, class, faults, scroll stop and hot-plug pass on both processors; open: a button held at a hand-over is not released, the check's session switch does not happen yet, and it read open devices wrongly (fixed).
- 2027-01-02T08:31Z Rerunning both processors: release of a held button at a hand-over added; the check's session switch fixed (seatd numbers its clients from 0).
- 2027-01-02T08:54Z The return-of-session failure was the check's own: it gave the session back within 62 ms of taking it, before the compositor had finished closing its devices, and the return was then never dispatched (read from the seat daemon's log; likely the same with the udev backend, not tried). The check now waits a moment. Full checks running on both processors (runs 53274936550, 53274938745).
- 2027-01-02T09:36Z Full checks pass on x86_64 and arm64 (runs 53276758089, 53276760401, commit b9e6d407af): input devices 28/0, pad reader 51/0, swipe 8/0, lights 8/0, new unit tests. The lights check failed twice on x86_64 in earlier runs (a keyboard plugged in later stayed dark); comparing with main now.
- 2027-01-02T09:56Z Correction to my earlier note: the failed return of the session was not a matter of timing (a 2 s wait changed nothing). It followed the check asking the seat daemon for a session that does not exist; with the checks counting sessions, all returns pass. Keyboard lights: 16 runs each of main and this branch, all 8/0, so the two dark-keyboard failures were not reproduced. Ready for the coordinator's review; not marked done.
- 2027-01-02T09:59Z Read by the coordinator at b9e6d407af and accepted. It lands by itself, before the rest: the compositor follows the computer's input devices itself, and our own touchpad reader is in it, switched off.
  - Full checks green on x86_64 and arm64 (53276758089, 53276760401).
  - Still unexplained: a keyboard plugged in later stayed dark twice in early runs, and not once in 32 runs since.
  - To be tried on a real computer before this is closed: keyboard, mouse, touchpad, plugging in and out, sleep.
- 2027-01-02T11:27Z On main with desktop 100 (e53e7a2665), its checks green on both processors (53288253972). Our own reader is in it and off. It stays open until it was tried on the M1 Air: typing, the touchpad, a mouse plugged in and out, the lid, sleep and wake.
