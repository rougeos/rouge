---
id: T2690
title: Question whether it is you: the smaller points of the last reading
status: done
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T10:08Z
parent: T2641
---

## Goal

The question whether it is you was read once more before it landed, by a reader who had not seen it. Nothing held it back. This task takes in the smaller points of that reading: where the keyboard goes back to in rarer cases, one rule for every place that shows an app's name, and checks that prove more than they do now.

The list is with the coordinator.

## Done when

- [x] Each point of the list is repaired, or answered with a reason
- [x] Each repair has a check that was seen red without it
- [x] The checks named in the list tell the window beneath from the topmost one

## Log

- 2026-12-30T02:30Z started
- 2026-12-30T02:34Z Started in the worktree: reading the list and the code
- 2026-12-30T03:35Z Two commits on the branch: card keys and focus, and one rule for foreign names; node tests of both apps pass. Unit tests, build and steps follow
- 2026-12-30T04:07Z Green on a hosted runner: unit tests (774), clippy, the four steps on both renderers. desktop and kit runs started; checks without the repairs run on the Mac's Linux machine
- 2026-12-30T04:19Z A type error found by the kit run is fixed; kit run started again. Handing over to a fresh agent tonight; the note is in build/handoff-kit
- 2026-12-30T04:55Z Run 52677772663 read: two real failures. The disk check needed the change already on kit/joint-79, now merged; a spoken-name check still expected a name longer than the new 40 character limit, now updated. New run started
- 2026-12-30T05:02Z The two checks still owed were seen red with their repair taken out, in the local Linux machine. The repairs are unchanged. Waiting for the new runs
- 2026-12-30T05:49Z Head b3524166c6: the kit run 52682537007 and the desktop run 52682536961 are green, every job read for kit and desktop.
  - The weak checks were gone through; the window beneath is now told from the topmost one.
  - Still open: one point of the list. With the coordinator.
  - Without a check of their own: the name cut at a few call sites. With the coordinator
- 2026-12-30T05:49Z checked: Each repair has a check that was seen red without it
- 2026-12-30T05:49Z checked: The checks named in the list tell the window beneath from the topmost one
- 2026-12-30T05:50Z The coordinator read the whole change: right. Item 2 is open again, because two small repairs have no check of their own yet. They get one before this lands.
- 2026-12-30T05:54Z Working on the last checks of the question
- 2026-12-30T06:47Z checked: Each repair has a check that was seen red without it
- 2026-12-30T06:47Z The last checks of the question are in (head 4ce215da92); kit run 52690364204 and desktop run 52690364050 are green, every job read. With the coordinator
- 2026-12-30T06:48Z checked: Each point of the list is repaired, or answered with a reason
- 2026-12-30T06:48Z Read by the coordinator and accepted at 4ce215da92; both of its runs are green. What was open on the first item is answered by the base system, which limits how often an app may ask since image 31. It goes into the 80th build.
- 2026-12-30T10:08Z done

## Result

The last points of the question whether it is you are repaired, each with its check. On main with the 80th build of the desktop (2ccd649152).
