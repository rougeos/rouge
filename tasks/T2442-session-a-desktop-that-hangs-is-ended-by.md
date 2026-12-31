---
id: T2442
title: Session: a desktop that hangs is ended by its unit's watch, started again and locked
status: done
owner: t1940-between
area: os
created: 2026-12-28
updated: 2026-12-29T02:46Z
---

## Goal

From T2425 the compositor asks its unit to watch it from `READY=1` on (`WATCHDOG_USEC` at run time): 30 s without a sign of life with somebody there, 5 minutes with nobody. The code is on `kit/t2425-watch-65` and is meant for the 65th round of Kit; its own checks were still running when this was written.

Kit's check stops the compositor and sees that no sign comes. It has no service manager, so what follows is the base's to show.

**The case**, beside G5:

- Take `--start open` off the command line, as G5 does for "without the option it starts locked": the TEST image's drop-in would start it open again.
- Sign in, wait until the desktop is there, unlock it, and note the compositor's process.
- Stop that process with SIGSTOP. Move nothing and press nothing.
- It must be ended 20 to 30 s later: the unit's `Result` is `watchdog`, and the process is gone. (The last sign may be 10 s old when it stops.)
- It must be started again by `Restart=on-failure`: a new process, `active running`, `NRestarts` one higher, a new login session.
- It must be locked: `lock_state` says so.
- Before the first key, wait until the check of the password is there again: the new compositor has to get `ready` on `/run/rouge/accounts-check`. Then the password opens it.
- Note the seconds from SIGSTOP to the end, to `READY=1`, and to the check being there.

**The start limit does not hold for hangs as it is** (worked out, not tried). It is three starts within 120 s, and the fourth is refused.

- One round is the start, the time until the hang, 30 s, the end with `session-down`, and 1 s of pause.
- A hang right after each start: about 33 s a round, so the fourth start comes at about 100 s and is refused.
- A hang 10 s after each start: 43 s a round, so the fourth comes at about 129 s and is allowed. It goes on like that without end.
- With 180 s in place of 120 s, rounds of up to 60 s would reach the limit. The price: three crashes within three minutes end the session, where it is two today. Whether that is right is for OS to say.

**A core:** none is expected. On a screen the compositor sets `PR_SET_DUMPABLE` to 0 at its start (`shut_memory`), because passwords are typed into it. This is read in the source and not tried with SIGABRT.

**Not covered by any of this:** a compositor held in the kernel, by a graphics driver that never returns, cannot be ended by a signal. What the unit does then is not known.

Asked for by kit-coordinator, 2026-12-28.

## Done when

- [x] The TEST image's session test, beside G5: a compositor stopped with SIGSTOP while somebody is there is ended by the service manager, started again and locked, and the seconds from the stop to each are in the evidence
- [x] The same test stays red when the unit is not watched (the compositor before T2425, or WATCHDOG_USEC=0)
- [x] Several ends by the watch in a row end at the sign-in screen, also where each hang comes 10 s after the start; what a person sees meanwhile, and for how long, is written down
- [x] Shown that the end by SIGABRT writes no core of the compositor, and how long the process takes to be gone
- [x] Once on the real machine: a hang made with SIGSTOP, and the seconds from there to a desktop that can be used

## Log

- 2026-12-28T17:36Z assigned: t1940-between
- 2026-12-28T17:36Z Decided: three starts within 180 s in place of 120 s, for the reason in the task. Three crashes within three minutes then end at the sign-in screen.
  - The test gets the id G42 and is written now; it is shown red on an image whose desktop asks for no watch, and green once Kit's sixty-fifth is in an image.
- 2026-12-28T17:37Z started
- 2026-12-28T17:43Z Written, nothing run yet: the start limit of 180 s in the session's unit, spec 34 and G5's text; the test G42 (os/tests/desktop-watch-guest.py). Next: its part in the guest is tried against a stand-in compositor under a service manager, green and red, before an image is asked for.
- 2026-12-28T17:56Z Two commits on base/desktop-watch, not pushed: ed92886bb the limit of 180 s with spec 34 and G5's text, bf055c158 the test G42. Source checks: 37 passed, 0 failed, 4 not run on the Mac.
  - The guest's part was tried under systemd 259 against a stand-in for the compositor (lock, login session and sign-in screen played), not on an image yet.
  - Not watched: red at "hang 1: ended by the watch", in one line, after 40 s, and nothing more is tried.
  - Watched, 180 s: three hangs ended by the watch 25 to 30 s after the stop, Result watchdog, the process gone within 0.01 s of the signal, ready again 1.5 to 1.8 s later, the fourth start refused.
  - The same with 120 s: the fourth start was allowed, 137 s after the first, and the test was red there.
  - Open: that a core would be seen (the trial's machine keeps none), the lock, the password, and the test's whole time. The run on the twentieth's image shows the first of them.
- 2026-12-28T17:57Z Pushed bf055c158. The red run is started: 52352746265, G42 alone on the image of run 52339641444, whose desktop asks for no watch while somebody is there.
- 2026-12-28T18:12Z The red run: 52352746265, G42 of bf055c158 alone on the image of run 52339641444, whose desktop asks for no watch. The job took 11.4 minutes, G42 itself 79 s.
  - Red at "hang 1: ended by the watch" and at nothing else: not ended in 40.1 s, Result success, WatchdogUSec 0 at the stop. Nothing more was tried, and the machine shut down in 1.4 s.
  - True before it: signed in and locked, the typed password opened it, and a program that aborts is in the list of cores, so a core would be seen.
  - Not run by it, as it ends at the first hang: the new start, the second password, the two hangs in a row, the sign-in screen. They come with the desktop that asks to be watched.
  - de03a012b, not pushed: G42 moved to the group people, and two comments with the old start limit corrected. Source checks: 37 passed, 0 failed, 4 not run on the Mac.
- 2026-12-28T18:12Z checked: The same test stays red when the unit is not watched (the compositor before T2425, or WATCHDOG_USEC=0)
- 2026-12-28T19:52Z blocked: Written and read. It waits for the desktop's sixty-fifth version, which has the other half, and goes with it into the twenty-second joint branch.
- 2026-12-28T19:56Z The desktop that asks to be watched is on main (3d698d72c). G42 runs in the image of the twenty-second, the first with both halves; its rows are read then: the new start, the second password, two hangs in a row, the sign-in screen.
- 2026-12-28T19:57Z Before the twenty-second's image is built: the elements on main still take the desktop at 6429447392 (the sixty-fourth), which has no watch. The watch is c921b4b6a1. Until the elements are moved to a commit that has it, G42 is red at its first hang in any image.
- 2026-12-28T20:23Z In the twenty-second joint branch, whose full run is 52378108775 since 20:22Z. Its rows are read when that run's tests have ended.
- 2026-12-28T21:56Z G42 is read in the run of the final tree of the twenty-second branch, as run 52378108775 is cancelled. Nothing is ticked until then.
- 2026-12-28T21:56Z The run of the final tree is 52393649404.
- 2026-12-28T22:57Z G42 is green on x86_64 in the twenty-second's run (52393649404, 40764c5b9d), the first image with both halves: 13 rows, 141 s.
  - A desktop that is stopped in front of a person is ended by its watch after 27.7 s. It says that it is ready again 29.3 s after the stop, and its password can be checked after 29.0 s. It is a new login session, locked, and the password opened it.
  - The process was gone 0.02 s after the signal, and no core was written, at none of the three hangs. A program that aborts beside it is in the list of cores.
  - Three in a row, the second and the third each stopped 10 s after a start: ended after 25.1 and 25.2 s. The fourth start is refused, and the sign-in screen is in front.
  - What a person sees, from the test's pictures: the desktop stands still for 25 to 28 s, then a black screen for about 1.5 s, then the desktop's own plain lock picture for about 1 s, then the locked screen. After the third hang the screen goes black; that the sign-in screen is in front there is the login service's word, no picture of it was kept.
  - Left: once on a real machine.
- 2026-12-28T22:57Z checked: The TEST image's session test, beside G5: a compositor stopped with SIGSTOP while somebody is there is ended by the service manager, started again and locked, and the seconds from the stop to each are in the evidence
- 2026-12-28T22:57Z checked: Several ends by the watch in a row end at the sign-in screen, also where each hang comes 10 s after the start; what a person sees meanwhile, and for how long, is written down
- 2026-12-28T22:57Z checked: Shown that the end by SIGABRT writes no core of the compositor, and how long the process takes to be gone
- 2026-12-28T23:40Z What is left is item 5 alone: once on the test PC, a hang made with SIGSTOP, and the seconds from there to a desktop that can be used.
  - The same visit has two things of T2398 to look at: the seconds from the cover to the look with a real card, and the look at the real size of its screen.
  - With Kit, for a later version: READY=1 (T2398).
- 2026-12-29T00:02Z On main (463cddb27f, full run 52404729987). Left: once on the real machine, with the new image.
- 2026-12-29T02:45Z On the test PC, with the twenty-second image (1.20261229.8505): a desktop stopped with SIGSTOP was ended by its watch after 29.6 s, and a new one ran at 31.4 s; within half a second more the bar, the dock and the lock's program were in.
  - All windows came back where they were, those of an app from the store too.
  - It came back open, because the TEST image starts its desktop open (`--start open`). That it comes back locked is seen by G42, in a virtual machine.
- 2026-12-29T02:46Z checked: Once on the real machine: a hang made with SIGSTOP, and the seconds from there to a desktop that can be used
- 2026-12-29T02:46Z done
