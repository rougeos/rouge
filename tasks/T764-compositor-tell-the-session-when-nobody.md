---
id: T764
title: Compositor: tell the session when nobody is using the machine
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-25T08:43Z
blocked: A reading on real devices: a keyboard, a touchpad and a lid each counted as somebody there, on the owner's laptop when it is next restarted. Everything else is on main.
---

## Goal

Our compositor tells no client when nobody has used the machine for a while. The automatic brightness (T601) needs it to dim the screen and the keyboard's light, and to bring them back at the first touch; the automatic lock and sleep will need the same.

The compositor offers the standard protocol for it, ext-idle-notify-v1, to the session's own programs. How long a person has been away is private, so by default no app gets it (D184).

## Choice

May apps that are not ours keep the screen on?

A video, a call or a slide show asks the system not to dim, lock or sleep while it runs. Until you answer, no app can.

Your answer holds for every way an app has to ask for it.

A closed lid, or choosing Sleep, always puts the machine to sleep, whatever you pick here.

1. Yes, while the app's window can be seen. The menu bar shows which app does it, with a way to stop it. (my pick)
2. Only after the person has said yes, once for each app.
3. No, only Rouge's own apps. A video in another browser would dim.

Lean: 1

## Answer

- 2026-12-23T14:27Z option 1: Yes, while the app's window can be seen. The menu bar shows which app does it, with a way to stop it. (my pick)

## Done when

- [ ] The session's programs are told after the time they ask for, and again at the first input; input from every device counts
- [x] A program that keeps the screen awake is respected, and what may do so is written down
- [x] Not offered to apps; a check for it (T609's table)
- [x] Checks, the README, a run read, both outside readers, landed; the OS coordinator told of the new global

## Log

- 2026-12-23T11:36Z assigned: t451-window-align
- 2026-12-23T11:36Z started
- 2026-12-23T11:38Z Read first, nothing written yet.
  - Keeping awake today: we offer zwp_idle_inhibit_manager_v1 to nobody, and ext-idle-notify-v1 to nobody. Neither name is in the compositor.
  - A finding for T601: kit-system is not a client of the compositor. Apps start it, so by T609's table it would be refused. The part that dims must be started by the compositor as one of the shell's pieces, which gives it the private connection the table asks for.
- 2026-12-23T11:38Z The design, sent to the coordinator before any code.
  - Offered: ext-idle-notify-v1 (version 2) and zwp_idle_inhibit_manager_v1, both to the shell's own pieces only, in globals.rs. No app gets either until the owner has answered.
  - The notices are our own code, one file. The library's module does not fit: a keep-awake that starts when the machine is already idle sends 'resumed' at once, so it could light the screen in an empty room; the protocol says it must not. It also never sends 'resumed' to a program that has released its seat. For keeping awake, the library's module fits.
  - Counts as use: every event of every device (keys, buttons, movement, scrolling, gestures, touch, pens), the lid opening, and the person coming back from another console. Keys the compositor keeps for itself (volume, console switch) count too: a person pressed them.
  - Does not count: a held key's repeat, a device plugged in or out, the lid closing, a window moving under the pointer. No program can move the pointer today.
  - Keeping awake counts only while the surface was on screen in the last frame. It holds, it never wakes. When it ends, each timeout starts from there.
  - Timers: one for all requests. Input only writes down the time. The timer wakes at most once per timeout while someone types, and not at all once every program has been told.
  - Sleep: the clock stands still while the machine sleeps, and waking tells programs nothing. The first input after it, the lid included, tells them. A machine that wakes with nobody there stays idle.
  - Who keeps it awake is not in either protocol. The menu bar would get it on the shell's feed; that comes with the owner's answer.
  - Checks: the rule in unit tests with a made-up clock; a headless step with short timeouts; a line for each kind of client (a piece, an app, a sandboxed app).
  - Not known: whether the power button reaches the compositor as a key when it wakes the machine. If it does not, the screen stays dimmed until something is touched.
- 2026-12-23T11:38Z blocked: Waiting for the coordinator's word on the design, before the code.
- 2026-12-23T11:39Z What T601 needs, from mac-coordinator (message 5317): one timeout for the keyboard's light, 30 s by default, from 5 s to 3600 s, or none; to be told at once when someone is back; and whether anything keeps the machine awake, not which program.
  - The protocol has all of it. It has two kinds of request: one that respects a keep-awake and one that looks at input alone. The keyboard's light can use the second, so that it goes out during a film; the screen the first. No extra signal is needed.
  - Still asked: os-coordinator, for lock and sleep.
- 2026-12-23T11:39Z What lock and sleep need, from os-coordinator (message 5319), and how the design has it:
  - any timeout, from seconds to an hour, changed while it runs: a request is destroyed and made again. No length is fixed in the compositor.
  - input alone, whatever keeps the machine awake: the protocol's second kind of request
  - 'no input since the wake for N seconds' (D166): a new request made at the wake, since its time counts from then. The compositor does not have to notice the sleep.
  - a wake is not a person: as designed, waking tells nobody anything
  - which app keeps it awake, by its app id, and the process behind it: in neither protocol. For the shell's feed, later.
  - For the owner's question: a closed lid always sleeps (D135), whatever the answer. That an app may hold off idle sleep is so far only spec 22's proposal (section 3), not a decision.
- 2026-12-23T11:45Z asked: May apps that are not ours keep the screen on? A video, a call or a slide show asks the system not to dim, lock or sleep while it runs. Until you answer, no app can. Your answer holds for every way an app has to ask for it. A closed lid, or choosing Sleep, always puts the machine to sleep, whatever you pick here. (1: Yes, while the app's window can be seen. The menu bar shows which app does it, with a way to stop it. (my pick); 2: Only after the person has said yes, once for each app.; 3: No, only Rouge's own apps. A video in another browser would dim.)
- 2026-12-23T11:45Z unblocked
- 2026-12-23T11:45Z The coordinator accepted the design (message 5350): our own code for the notices, the library's module for keeping awake, both only for programs the compositor starts. The owner has been asked about other apps. Which app keeps the machine awake goes on the shell's feed later: a place is left for it, nothing is built.
- 2026-12-23T11:52Z The code is written and pushed (d7f2d72fc on kit/t764-idle): src/idle.rs with its rule tested on a clock moved by hand, both globals for the shell's pieces only, the step nobody_there, and more lines in sandboxed. Not built yet: one job on the build machine is started, with three breaks made on purpose that the check must catch.
- 2026-12-23T11:53Z Pushed 36c82bf30: the README, the upstream list's row, T586's owed line, and a fix found by reading (a lid's event was read through the wrong type and would not have built). The build machine's line has seven jobs; mine is 20261223-115340-6b10, last in it. The outside readers' prompt is ready (87 KB, masked) and is sent once the job has passed.
- 2026-12-23T12:05Z The first job (20261223-115340-6b10) says passed and is not: the build stopped on one borrow error in src/idle.rs, and the older steps ran on a binary an earlier build had left. None of it counts.
  - Fixed in a7d9ba2f3. The job now removes the old binary, stops when the build fails, and ends with a failure if any step fails or a break made on purpose is not caught. It runs as 20261223-120536-47dc.
- 2026-12-23T12:31Z The build machine's job 20261223-120536-47dc, at a7d9ba2f3, read whole: build, lint and 186 unit tests pass (8 are this task's); nobody_there passes with pixman and OpenGL ES, and with both at 2 processors; sandboxed and seven older steps pass with both renderers.
  - Three breaks made on purpose were each caught: a surface that is not seen keeping awake (5 lines fail), a keep-awake that starts taken for the person (4), the notices offered to everyone (4).
  - The second break was not quite the one meant: it sent no resumed event, so the line that says a film tells nobody that someone is back has not been seen to fail yet. The right break is in the job after the readings.
  - Head now 89f13906e (the step's measured time only). Not checked: a real device's events, a real lid, a real sleep, a hosted run.
- 2026-12-23T12:31Z checked: A program that keeps the screen awake is respected, and what may do so is written down
- 2026-12-23T12:31Z checked: Not offered to apps; a check for it (T609's table)
- 2026-12-23T12:44Z Both outside readers have answered (15 findings, several the same). Judged against the code; the fixes are pushed and being built.
  - Taken:
  - The session's return from another console counted as the person (both, high). A service can bring a console back with nobody there, at a wake for one. It no longer counts: the first event of a device does.
  - 'At most one wake-up in the shortest time asked for' was false: with a key every 600 ms and 1 s asked for, a model of the rule wakes 99 times a minute. Each input now moves the one timer, so typing wakes nothing.
  - Whether a surface was shown could be read between two frames, when a surface hidden and shown again still has its old answer. It is now read right after a frame pass, and at the session's pause, only.
  - A laptop folded into a tablet no longer counts, since that switch is told again whenever its device appears. Folding it back does.
  - The least time of 100 ms is gone: 0 is told at once, and once after each input.
  - Not taken, with why:
  - The timer lost when it cannot be set: in the pinned library setting one cannot fail (read in its source, its checksum the lock file's). The code now keeps one timer all the same.
  - An input read before a timer that is overdue: that is the library's order and the better one, since the person is back. It has a check now.
  - The whole time again after a film ends: meant, and in the README.
  - A cap on requests: only our own pieces can ask. To be looked at again if apps ever may.
  - Refused test requests counting as input: the check's own interface only.
- 2026-12-23T12:45Z A correction to the entry before: the fixes are pushed (264c26b05) but not being built. The build machine refused the job, 14 GB of disk free where a run needs 15, twice. As its guide says, the workflow does it instead.
  - Two more from the coordinator's reading (message 5842): the old timer now stays until the new one stands, and the README says why the whole time starts again after a film (it would darken the screen at once on whoever watched it).
  - Still owed on the build machine, since the workflow cannot do it: the breaks made on purpose, now four, with the right one for a film that starts with nobody there and a new one for the timer. No headless check can cover the session's return from another console; that fix is by reading only.
- 2026-12-23T12:46Z Two hosted runs of 264c26b05 were started by the coordinator: desktop 51335583236 and kit 51335577549 (with x86_64). T764 lands only after the four breaks have been seen to fail (message 5854); the coordinator is making room on the build machine.
  - The condition on the missing cap is written beside the rule in src/globals.rs (03c142b27, a comment only), not pushed until the runs have ended.
- 2026-12-23T12:46Z The build machine has room again: job 20261223-124607-6061 is started on 264c26b05, the same commit as the hosted runs, with the whole check and the four breaks.
- 2026-12-23T12:57Z Hosted desktop run 51335583236 on 264c26b05: every part green, no FAIL, 187 unit tests pass. nobody_there gave 0 failed with pixman and with OpenGL ES (16.9 s each, as its table says), the two new lines included, and the lines where a person's program and an app bind the shell's globals by number are there with both. Still to come: the kit run and the build machine's job with the four breaks.
- 2026-12-23T13:17Z Kit run 51335577549 at 13:07 UTC: seven of the eight arm64 test jobs green, behaviour-2 going, x86_64 after it. The build machine's job with the four breaks is still in line.
- 2026-12-23T13:19Z Build machine job 20261223-124607-6061 on 264c26b05, read whole: lint and 187 unit tests pass, the step `nobody_there`, the sandboxed clients and seven neighboring steps pass on both renderers. The four breaks each fail, on the lines meant for them:
  - a surface not seen keeps awake too: 5 lines (covered, hidden, seen again, never shown);
  - a keep-awake that starts is taken for the person: 4 lines, the first being "a film that starts with nobody there tells nobody that someone is back";
  - the timer left where it was at an input: 1 line, 3 wake-ups while someone types;
  - offered to everyone: 4 lines, a person's program and an app, both by what is offered and by binding the number.
  - Kit run 51335577549: all arm64 jobs green; x86_64 is building.
- 2026-12-23T13:38Z Kit run 51335577549 on 264c26b05, read whole: every job green on arm64 and x86_64, 7,175 PASS, no FAIL. UNJUDGED are the lines that need our compositor on x86_64 (not built there), four that need a user namespace, and two timings on a slow x86_64 runner.
  - main had moved (T511's activation tokens): merged into the branch as 05054206d, two conflicts, both of lists standing side by side (a test request, a step). The branch now also has 03c142b27, the condition on the missing cap beside the rule in globals.rs. A desktop run of the merge is going, 51345901297: it is the one to land on.
- 2026-12-23T13:49Z Desktop run 51345901297 on the merge 05054206d, read whole: green, 3,047 PASS, no FAIL, 200 unit tests and the lint; `nobody_there` passes with both renderers (16.9 s and 17.0 s), and so do T511's `activation` and the sandboxed clients beside it. The branch still merges into main without a conflict. Ready to land.
- 2026-12-23T13:50Z On main: b5d602660. The OS and the Mac coordinators are told of it by the kit coordinator.
  - The task stays open for two things:
  - the owner's answer on whether an app that is not ours may keep the screen on;
  - real devices: a keyboard, a touchpad and a lid counted on a machine, which nothing headless covers (Done when 1).
- 2026-12-23T13:50Z checked: Checks, the README, a run read, both outside readers, landed; the OS coordinator told of the new global
- 2026-12-23T14:27Z answered: option 1 (Yes, while the app's window can be seen. The menu bar shows which app does it, with a way to stop it. (my pick))
- 2026-12-23T14:29Z The owner answered the question on other apps (2026-12-23, passed on by the kit coordinator, D241): "Yes, while the app's window can be seen. The menu bar shows which app does it, with a way to stop it." It is work of its own, after T810. This task stays open for real devices only.
- 2026-12-23T16:09Z Nothing runs here: what is left is the reading on the laptop (the power button at a wake, real devices), at the owner's next restart of it.
- 2026-12-25T07:03Z No work is under way here. The part on other apps is built in tasks of its own (D241: T868, T1119). What is left is the reading on real devices, a keyboard, a touchpad and a lid, on the owner's laptop.
- 2026-12-25T08:43Z assigned: kit-coordinator
- 2026-12-25T08:43Z blocked: A reading with real devices (a keyboard, a touchpad, a lid) in the trial on the owner's laptop. Nothing to build is left.
- 2026-12-25T08:43Z blocked: A reading on real devices: a keyboard, a touchpad and a lid each counted as somebody there, on the owner's laptop when it is next restarted. Everything else is on main.
