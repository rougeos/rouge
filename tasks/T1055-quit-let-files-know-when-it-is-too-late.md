---
id: T1055
title: Quit — Let Files know when it is too late to start the first transfer
status: done
owner: t486-app-lifetime
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
parent: T858
---

## Goal

Files can be checking its source folder while its queue is empty. Explicit Quit can then see no unfinished work and accept. Before onClosing reaches the worker, Files can finish the folder check and publish its first transfer. setUnfinishedWork returns no answer about whether Quit already won.

In T1053, holding the closing event after a modeled acceptance let both a real copy and a same-volume move commit. A refusal before dispatch prevented both. The interval on a running desktop has not been measured. The Files transfer UI is still in design.

Please provide a public way to order a first work announcement against an explicit Quit so Files knows whether it can start work. Preserve D524 and the distinction between closing a browser and quitting.

## Done when

- [x] Agree on the smallest interface with Apps. Cover an explicit Quit accepted before the first announcement, one deferred by existing work and a later announcement after canceling Quit. A separate status read before registering would leave a gap.
- [x] Check the actual worker and host boundary on both Linux architectures. Confirm that accepting Quit cannot silently allow a subsequent first job, that force quit still works and that ordinary window close remains separate.

## Log

- 2026-12-23T21:21Z assigned: t486-app-lifetime
- 2026-12-23T21:24Z started
- 2026-12-23T21:24Z The interface is written and sent to the apps coordinator (branch kit/t1055-may-start, f9b41cfbb, in the page work-under-way.md).
  - setUnfinishedWork returns whether the app may start the work: false once a quit was accepted. The call is synchronous, so no older answer can be taken for a newer job.
  - Read in the code: a quit is accepted in one function on the drawing thread, for the Quit command, a Mac quit and the close of a one-window app. It lets its lock go before the quit is noted, which is the gap. Nothing takes an accepted quit back, and a kept app window close does not reach it.
  - Next: the build, with a check that holds the closing back.
- 2026-12-23T21:27Z The interface is agreed with the apps coordinator, and the first item of Done when with it. Written: fc1197de3 on kit/t1055-may-start.
  - The accepted quit is noted under the lock that holds the work, and setUnfinishedWork returns the answer.
  - The new part of the lifetime check, start, holds the backend between an accepted quit and its closing, and has the app announce its first work there. Five ways to end: Quit, Quit with no window, the close of a one-window app, the own quit(), SIGTERM.
  - Two hosted jobs run it, x86_64 (gh-51441993225) and arm64 (gh-51442008749): with the repair three times, then with the answer always yes and with the quit not noted, which must both make a file.
- 2026-12-23T21:27Z checked: Agree on the smallest interface with Apps. Cover an explicit Quit accepted before the first announcement, one deferred by existing work and a later announcement after canceling Quit. A separate status read before registering would leave a gap.
- 2026-12-23T21:47Z The check shows the fault and the repair, on both Linux architectures (gh-51442008749 arm64, gh-51441993225 x86_64, head fc1197de3).
  - With the repair, three rounds each: in all five ways to end, work announced after the accepted quit is refused and no file is made. The part closing: 12 PASS, 0 FAIL.
  - With the answer always yes, as before: a file is made in all five. With only the note at the accepted quit taken out: in the three that go through it.
  - Types pass. sway.memory was red once on arm64 with the repair, on the first run after a build: T1011, whose fix is not on this branch.
  - Open: npm test ended with exit 1 on x86_64, and the job kept too little to say which test. A second job runs it on the branch and on its base.
  - Clippy did not run: the container has none.
- 2026-12-23T21:59Z checked: Check the actual worker and host boundary on both Linux architectures. Confirm that accepting Quit cannot silently allow a subsequent first job, that force quit still works and that ordinary window close remains separate.
- 2026-12-23T21:59Z Ready: fc1197de3 on kit/t1055-may-start.
  - The exit 1 of npm test was the job, not the change: three Files tests need the native module, which was not built yet, and they fail the same on the base. With it built (gh-51446631087, x86_64): npm test 1,437 pass, kit-core 438, the backend 46, no failure.
  - Force quit and the close of a kept app window behave as before: their lines of the lifetime check pass on both architectures.
  - Not run: macOS (its module has no hooks, so the order cannot be forced there; read in the code: a Mac quit goes through the same function), the half under our compositor, clippy.
- 2026-12-23T22:44Z done

## Result

On main in 4cacf5784: an app asks before its first work under way whether it may start; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS).
