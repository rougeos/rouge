---
id: T2434
title: Desktop: the dock's space is there when the session says that it is ready
status: in-progress
owner: t822-split-view
area: kit
created: 2026-12-28
updated: 2026-12-28T21:36Z
blocked: The base's twenty-second image, which has this build (its run is going): READY=1 with the dock's space in, read in its test G3.
parent: T780
---

## Goal

The session tells the system that it is ready once the menu bar and the dock have taken their space, or after 2 seconds at the latest.

In the image test G3 (run 52330790450) the menu bar was in after 1.1 s, and the dock was not in after 2 s. The runner was 1.5 times slower than usual and drew without a graphics processor.

For a person on a slow computer: a window that opens at once lies where the dock comes, and moves when it does.

Until this is done, G3 writes a late dock down instead of failing for it. A late menu bar still fails.

## Done when

- [ ] On an image in a virtual machine, READY=1 is sent with the dock's space in, not at the bound of 2 s
- [ ] OS's check G3 asks for the dock again as it did

## Log

- 2026-12-28T16:34Z assigned: t822-split-view
- 2026-12-28T16:34Z Kit coordinator: given to t822-split-view, for the 65th build. First a measurement of where the time goes, then the repair.
- 2026-12-28T16:34Z started
- 2026-12-28T16:38Z Worktree and branch kit/t2434-dock-ready from joint-64b. Read so far:
  - No product code writes the dock's size yet: only its check does, straight into the file. So today every person has the regular size.
  - In the image's run the bar's space is in with its surface's first commit, before anything is drawn (1.1 s). The desktop's program then makes its drawing device, 0.6 s and more; the dock's surface is asked for in a second update, once the store is read. That it waits behind the bar's first frame is a guess until measured.
  - Measuring: gh-52338704378, times of each step, 5 starts each: quiet, all processors busy, two processors.
- 2026-12-28T16:49Z Measured (gh-52338704378, arm64 without a graphics processor, medians of 5 starts, ms from the compositor's start):
  - quiet: the bar's space 167, the file read 218, the dock drawn by our code 223, the dock's surface asked for 2515, its space 2516, the bar's first frame 2517.
  - two processors, two other programs busy: the bar's space 367, the file read 496, the dock's space 5551, the bar's first frame 5554.
  - So reading the file costs about 60 ms, and the rest is the wait behind the bar's first frame: the drawing thread makes the device and draws it before it takes the next update. Icons and the dock's own frame have no part in it.
  - A trial with the dock in the first update: its space is in at 174, and at 361 on two busy processors, with the bar's.
  - So the size has to be known in the first update. Plan: the dock reads its size from the file in its first render, without waiting for anyone; the default is right where there is no file; what cannot be read at once waits for the store as today.
- 2026-12-28T16:52Z Repair on the branch (507ca26ba): the dock reads its size from the file in its first render, so its surface is asked for in the program's first update, with the bar's. No file: the first size. A file that cannot be read at once (another process has it, a newer version, damaged): the store says, as before.
  - The dock itself is drawn as before, whole, once the kept apps and the installed ones are known.
  - Checks: dock.keeps-its-room-with-the-bar (new), dock.the-room-is-right-from-the-first and dock.kept-over-a-restart (stricter), three tests of the read. None goes by a time: they read the order in the program's own lines.
  - Job gh-52341283255: the tests, four parts, nine faults, the times again. t061-frost and t2390-dock-windows know the lines.
- 2026-12-28T17:07Z Job gh-52341283255 on 507ca26ba, medians of 5 starts, ms from the compositor's start, before and after:
  - quiet, no file yet: the dock's space 2484, now 171 (the bar's 170).
  - quiet, a file is there: 2516, now 171.
  - all processors busy twice over: 6550, now 430 (the bar's 430).
  - two processors: 2624, now 169. Two processors, two other programs busy: 5551, now 353 (the bar's 352).
  - Reading the size costs 1 to 2 ms, and the bar's space is in as early as before.
  - All nine faults were seen red, each in the line named beforehand. The database's 31 tests pass. The parts desktop-program, launcher and notices pass.
  - Not judged yet: most of the dock's own part. It stopped at its first window, because my job had not built the compositor's small client. Again, with it, three times: the next job. It also looks at the screen, whether the dock comes whole.
- 2026-12-28T17:22Z Job gh-52344032436 on 507ca26ba: the dock's own part three times, 44 pass and none red each time, 53 s.
  - On the screen, 8 starts each: the dock is whole in the first picture it is in, before and after the change, and it does not change after. It is there about 0.1 s earlier (median 2484 ms, was 2605).
  - The 64th is on main, so the same commit is now on kit/t2434-65, cut from main (e3c4219ca). It applied without a conflict; types and plain tests pass.
  - Last job on that head: twelve parts that run the desktop's program, the tests of the database, the live queries and the framework, and the nine faults again.
- 2026-12-28T17:26Z Kit coordinator: read and accepted for the 65th build at e3c4219ca, once its last job is green.
- 2026-12-28T17:41Z The last job on kit/t2434-65 at e3c4219ca is green (gh-52346560764):
  - twelve parts that run the desktop's program: 334 pass, none red, none unjudged. The dock's own among them.
  - Tests: the database 32, the dock 22, the live queries 102, the framework 240, none red or skipped.
  - All nine faults red again, each in the line named beforehand.
  - One thing to look at: with the old behavior put back, two more lines of the dock's part were red once, which had nothing to do with the fault as far as I see: dock.a-press-on-one-behind-brings-it and dock.a-press-on-the-app-in-front-does-not-ask-it (T2390). The first press on an app behind was lost; the second, 0.5 s later, brought it. I run that function ten times in each state, to know whether it is rare on main too.
- 2026-12-28T17:50Z The repeat (gh-52350022263) did not judge the two lines: my job had not built the bundles of the check's other windows, so each start ended before them. Up to there: on the head 10 of 10 starts without a red line, with the old behavior 10 of 10 red in dock.keeps-its-room-with-the-bar alone. Again, with the bundles.
- 2026-12-28T18:07Z The two extra red lines were my own doing, not a fault of the dock or of its check (gh-52351592070).
  - They are red in 20 of 20 starts, 10 on the head and 10 with the old behavior: 'com.rougeos.Settings was not opened: no session bus'. My runner for the faults calls the check's function without the session bus that the part's own runner starts. In the part itself they are green, also in this job (47 pass, none red).
  - So what I wrote of a lost press is wrong, and nothing is to be repaired.
  - The one line that tells the two states apart, dock.keeps-its-room-with-the-bar: green in 20 of 20 starts on the head, red in 20 of 20 with the old behavior (this job and gh-52350022263).
  - Final head for the 65th: kit/t2434-65 at e3c4219ca. Not seen by me: the image in a virtual machine (both lines of Done when), x86_64.
- 2026-12-28T19:13Z Until this is done, G3 writes a late dock down and does not fail for it, on main with c679471ad. Take that rule out of G3 with the repair.
- 2026-12-28T19:14Z The sixty-fourth is in the images (c679471ad). G3 still writes a late dock down and does not fail for it, until this is done.
- 2026-12-28T19:19Z In the 65th's joint tree (kit/joint-65), on main with that build, about 22:30Z. The compositor's run of that tree is green on both processors.
- 2026-12-28T19:56Z On main with the 65th build (3d698d72c). Left: seen on an image, and the base's check G3.
- 2026-12-28T21:36Z blocked: The base's twenty-second image, which has this build (its run is going): READY=1 with the dock's space in, read in its test G3.
