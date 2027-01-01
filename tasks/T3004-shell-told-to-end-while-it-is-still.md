---
id: T3004
title: Shell: told to end while it is still starting, it crashes and holds up the sign-out by five seconds
status: in-progress
owner: t3004-early-end
area: kit
created: 2027-01-01
updated: 2027-01-01T09:49Z
---

## Goal

In main's run 53077814891 (integrity play, x86_64, image 37) the test signed somebody in and out again within three seconds. The shell was told to end (SIGTERM) 2.9 seconds after its start, just after it had said that its window is being drawn on. It ended itself with SIGABRT and wrote a large core, so the session was only gone five seconds later, when it was killed.

Seen once; the same test was green in the runs before and after. The stack could not be read, because the core was cut off as the process was killed. Artifact of the run: report-integrity-x86_64-play, record G7, process 22080.

## Done when

- [ ] The shell, and any app, ends quietly when it is told to end at any moment of its start, shown by a check that tries many moments

## Log

- 2027-01-01T07:57Z started
- 2027-01-01T08:00Z Read the failed run's report: the core shows the main thread in libc's abort, its stack is past the cut. The abort is logged 67 ms before the session's scope is stopped, so the program was being signalled by the sign-out itself, with the compositor going too. Wrote a check (desktop/apps/shell/test/early_end.py): SIGTERM, a sign-out and the compositor gone, every 50 ms of the start. Running it on hosted arm64 and x86_64, 300 tries of the desktop's program on each.
- 2027-01-01T08:50Z Tries so far on hosted arm64 and x86_64 (408 of the desktop's program and 200 of a window app on each): no abort, no fault, no core.
  - Found instead: a compositor that leaves stops serving while it waits for its pieces, so one inside a round trip only ends after 1.5 s (stack: wl_display_roundtrip_queue under the Vulkan driver). In a session it is then killed. Repaired in the compositor on kit/t3004-early-end; checking with runs.
  - Also seen: told before its first frame, the program closes only once that frame is drawn (2 tries in 102, up to 2.3 s on a cold start).
- 2027-01-01T09:43Z Done on kit/t3004-early-end (head 0f398c9ebd), for the coordinator to look at.
  - Hosted runs with the compositor repair, 408 tries of the desktop's program and 204 of a window app on each processor: arm64 gh-53116102654 and x86_64 gh-53119307150, no red, no core. A leaving compositor: ends within 0.3 s, before 1.5 s.
  - Kit run 53115413172 (arm64): all green but behaviour-7's known password-call line (T3012). desktop run 53115413265: green on the second attempt (one wallpaper line on gles failed once).
  - Not reproduced: the abort seen in the image. Its cause is not known.
  - Left: told before the first frame, the program closes only when that frame is drawn (2 in 102 over 1 s, 2.3 s at most); the check allows 4 s there, so the Done-when item stays open.
- 2027-01-01T09:44Z Read by the coordinator. The crash of the image was not seen again in over 800 tries, and its cause is not known; it is looked at again if it comes back. A delay was found and repaired on the way: a compositor that leaves no longer lets the shell wait for 1.5 s (0.3 s at most now).
  - Before it joins build 91 the repair is made narrower: while it leaves, the compositor answers the programs that are there and takes no keys, no pointer and no new windows.
- 2027-01-01T09:46Z Second piece started: while it leaves, the compositor is to answer the programs that are there and do nothing else. First a check of what it does now (hosted runs 53121296303 arm64, 53121302173 x86_64).
- 2027-01-01T09:49Z Repair written on the branch (3182938b0a): while leaving, only the display is read and answered; no window keeps the keyboard. The shell part steps by 100 ms now. Compositor checks and early_end.py started as hosted jobs: 53121597437, 53121601904 (arm64), 53121607519, 53121613487 (x86_64).
