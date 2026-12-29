---
id: T2425
title: Compositor: a desktop that hangs in front of a person starts again by itself
status: in-progress
owner: t2411-drag-stop
area: kit
created: 2026-12-28
updated: 2026-12-29T18:53Z
blocked: The test computer: the longest pause of the compositor's loop after a real sleep, the one measure still missing. Everything else is on main.
parent: T114
---

## Goal

Today the service manager watches the compositor only while nobody is there (T1552). If it hangs while a person uses the computer, the picture stands still, or is black, until they hold the power button.

It should be ended and started again by itself. The apps lose their windows, as after a crash, and the desktop then offers to open them again (T1806). The new session starts locked.

D173 asks for a watch for the whole time. The base's coordinator raised it on 2026-12-28.

The time must be long enough that slow work never sets it off: a slow disk, a graphics card that starts anew, a computer with too little memory. A first guess is 30 seconds while somebody is there, with a sign of life each 10 seconds; the 5 minutes while nobody is there stay, as they let the computer rest.

## Done when

- [ ] The longest time the compositor's loop goes without turning is measured: in the whole check, at a start, at a change of screens, after a sleep and on a busy machine
- [x] The unit is watched for as long as the compositor runs, with a time that is at least four times the longest one measured
- [x] A check stops the compositor while somebody is there, and sees it ended and started again, locked; a fault takes the sign of life away
- [x] specs/34-session.md says it, and the base's test of the session has it

## Log

- 2026-12-28T15:57Z assigned: t2411-drag-stop
- 2026-12-28T15:57Z Given to t2411-drag-stop, after T2411. The base needs no change for it: the compositor asks for the time itself. First the measurement of its loop, then the watch.
- 2026-12-28T16:20Z started
- 2026-12-28T16:22Z The measurement has begun. A scratch copy of the compositor (8f2aa4d65) has a timer each 100 ms in its loop and writes down how late it comes. That is how late a sign of life would be.
  - The whole check on arm64 in three parts: gh-52335700765 gh-52335716030 gh-52335731301
  - Five steps with 2, 8 and 40 other programs a core: gh-52335759650 (arm64), gh-52335783504 (x86_64)
  - The same with the machine's memory nearly used up: gh-52335795537 (arm64), gh-52335820239 (x86_64)
- 2026-12-28T16:45Z First half of the measurement, on the software driver (gh-52335759650, gh-52335795537 arm64; gh-52335783504, gh-52335820239 x86_64). The longest a sign of life came late, arm64 and x86_64:
  - Nothing else running 1.0 and 0.4 s; 2 other programs a core 1.7 and 1.2 s; 8 a core 4.1 s on both; 40 a core 19.2 and 21.9 s, nearly all of it waiting for a core.
  - Memory used up and swapping: 1.9 and 0.5 s.
  - Left out: turns of 5.2 and 24.4 s in the step `materials`, most likely the check's own request for many frames in one turn. The next run marks those.
  - The first part of the whole check broke off (my copy of the tree lacked a file) and runs again. Pixman under the same loads runs now.
- 2026-12-28T16:48Z Weights, asked by kit-coordinator: the compositor's session scope has CPUWeight=1000 once it is ready (session-up), the person's service manager with all apps has 100 together.
  - Run 52340375788 (branch kit/t2425-trial, never to land) repeats 8 and 40 other programs a core with these weights by cgroup, and as equals on the same machine.
  - The rule for the time: under 7 s with these weights, 30 s stands. Else a turn that waits for a core has to be told apart from one that hangs.
- 2026-12-28T16:56Z Part three of the whole check on arm64 (gh-52335731301, all its 90 steps, 305 compositors, nothing else running):
  - The longest that is the compositor's own: 0.8 s with pixman (the step `lookup`, by computing), about 0.65 s with the software driver.
  - Longer ones, up to 5.0 s, are stops that the check itself asks for: `test_stall`, a held frame, SIGSTOP, many frames in one request. Each was looked up in its step.
  - Part two broke off at the same missing file as part one, and runs again (gh-52341906621).
- 2026-12-28T17:12Z With a session's weights the longest a sign of life came late is 0.83 s (run 52340375788), with 8 and with 40 other programs a core alike. Pixman stays under 0.05 s. As equals on the same machines it was up to 34.9 s with the software driver and 1.7 s with pixman.
  - The longest honest case so far is 1.9 s, with the memory used up. So 30 s stands, by kit-coordinator's rule (under 7 s).
  - Not measured: a driver's reset, a real sleep, a start before READY=1. Some steps of parts one and two of the whole check are still to come.
  - Now building: one timer at all times, 30 s with a sign each 10 s while somebody is there, 5 minutes with a sign each minute while nobody is.
- 2026-12-28T17:16Z The watch is written, on kit/t2425-watch: 78ddfc72c (src/alive.rs and its checks) and f8e3b2a8a (documents). Not proven yet.
  - From READY=1 on: 30 s with a sign at least each 10 s while somebody is there, 5 minutes with one a minute while nobody is.
  - A sign goes with a turn that the loop makes anyway. The timer wakes it only when nothing else did.
  - Graphics drivers, read in Linux 7.4: they begin to start their chip anew after 2 s (amdgpu), 5 s (xe), 10 s (nouveau) and at most 20 s (i915). How long a chip then takes is not measured.
  - Running: gh-52345247338, the checks with five faults put back and the wake-ups at rest before and after; run 52345567376, the step held_pictures measured alone.
- 2026-12-28T17:21Z The two commits are now on kit/t2425-watch-65, cut from main (642944739): the old base was the joint branch as it stood early, which main holds in one piece. kit/t2425-watch stays as it is; the job with the faults runs on it.
- 2026-12-28T17:21Z held_pictures by hand on arm64 (run 52345567376): green with both painters, the longest wait of the loop 0.12 s. The whole check's other parts that broke off are left, as kit-coordinator said (#16591).
- 2026-12-28T17:26Z The rest of the second round (gh-52339913762 arm64, gh-52339941398 x86_64) changes nothing. As an equal of 40 busy programs a core, and so without a session's weight, the loop's longest was 0.93 and 0.68 s with pixman, and 24.6 and 25.3 s with OpenGL ES in software, inside the 35 s reported before.
- 2026-12-28T17:34Z Kit coordinator: d109a40e2 is read and accepted for the 65th build, on its runs. For the base system: how the unit starts anew, its limit of starts, and what a core costs in time.
- 2026-12-28T17:35Z The case for the base is T2442 (area os): ended, started again, locked, the seconds, the start limit, the core, and once on the real machine.
- 2026-12-28T17:35Z Found while writing it: the session's start limit (three starts within 120 s) does not hold for a desktop that hangs some 10 s after each start. A round is then over 40 s, so the fourth start is allowed, and it goes on without end. Worked out from the unit, not tried. OS decides (T2442).
- 2026-12-28T17:44Z First build of the watch (gh-52345247338, arm64, on 78ddfc72c): builds, clippy without a warning, its unit test green, and the step machine_sleeps green three times of three.
  - Seen red: the time not changed back (not-back), never the longer time (never-longer), a timer alone (timer-only), never watched (never-watched).
  - NOT seen red: no-sign. The fault was badly made: it took the sign out of the timer's callback, and the turn that the timer caused gave it all the same. The right one takes it out where every sign goes through; it runs now (gh-52350409888).
- 2026-12-28T17:44Z The wake-ups, measured for 300 s at rest with somebody there and nothing else running: 360 an hour in place of 0, all of them by the timer, and 60 ms of processor time an hour. A loop that turns anyway has none by the timer. With nobody there it is one a minute, by the code; that rate was not measured. What the service manager spends on a sign is not measured.
- 2026-12-28T17:44Z kit/t2425-watch-65 is on GitHub, head 5d774e993. The compositor's whole check on both processors: run 52350416551.
- 2026-12-28T17:49Z The right fault, no sign of life after the first, is red in two checks: signs of life all the while, and a sign as the loop goes on (gh-52350409888, arm64, on 5d774e993; the good build green in the same job). So all five faults were seen red. Left: the whole check, run 52350416551.
- 2026-12-28T18:00Z checked: The unit is watched for as long as the compositor runs, with a time that is at least four times the longest one measured
- 2026-12-28T18:00Z The compositor's whole check on 5d774e993, run 52350416551, read by its lines and not its color (T2411's mistake in that step): 16 of 16 parts on arm64 and x86_64 reached 'PASS: 0 failed', no line FAIL, no line UNJUDGED. The checks of the watch pass on both.
  - Ready for the 65th: kit/t2425-watch-65, head 5d774e993.
  - Not ticked, and why: the first item, as a real sleep and a graphics chip's reset are not measured; the third and fourth, as 'ended, started again, locked' is shown by the base's test (T2442, G42).
- 2026-12-28T19:19Z In the 65th's joint tree (kit/joint-65), on main with that build, about 22:30Z. The compositor's run of that tree is green on both processors.
- 2026-12-28T19:56Z On main with the 65th build (3d698d72c). Left: a real sleep, the base's test and its limit of starts (T2442).
- 2026-12-28T21:36Z blocked: The base's twenty-second image, which has this build: a real sleep, and its test of a compositor that hangs (T2442).
- 2026-12-29T18:53Z checked: A check stops the compositor while somebody is there, and sees it ended and started again, locked; a fault takes the sign of life away
- 2026-12-29T18:53Z checked: specs/34-session.md says it, and the base's test of the session has it
- 2026-12-29T18:53Z The base's test is done, on the image and once on the test computer: a desktop stopped in front of a person was ended within the limit, and a new one ran soon after. That it comes back locked is seen in the virtual machine's test. specs/34-session.md has the limits.
- 2026-12-29T18:53Z blocked: The test computer: the longest pause of the compositor's loop after a real sleep, the one measure still missing. Everything else is on main.
