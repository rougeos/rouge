---
id: T1583
title: Apps: an app that starts as the desktop goes away or comes back can crash
status: done
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T08:44Z
parent: T1522
---

## Goal

An app that starts while the desktop goes away or comes back ends with a status of its own and says why, never by a crash.

Seen once, in main's run 51897836288 (x86_64, the image of a68983c42, desktop of 2a72c8aca), in G8's step that kills the compositor:

- Files with a window open ended as it should: status 1, "Wayland display read error: Broken pipe".
- Its unit, a copy that does not follow the session, started it again. A process of that unit started after the first one left a core dump.
- The start after it worked.

The same step passed in the runs read before it, one of them with a newer desktop, so it is rare.

What it is not: a start with no compositor at all. On the test PC Files' unit was started 91 times with none there, and each ended with status 1 and one line that says why.

So the compositor was probably going or coming at that moment. T1522's result names two threads, read in the code and not run, that could still be reading as the renderer closes its display.

As installed, Files' unit follows the session, so a person hardly meets this. An app started by hand or from a terminal could.

## Done when

- [x] The crash is brought about in a check: starts of an app while its compositor goes away and comes back, many times
- [x] With the repair none of them ends by a signal

## Log

- 2026-12-26T06:17Z reworded the goal; it was:
  - An app that starts while the desktop goes away or comes back ends with a status of its own and says why, never by a crash.
  - Seen once, in main's run 51897836288 (x86_64, the image of a68983c42, desktop of 2a72c8aca), in G8's step that kills the compositor:
  - Files with a window open ended as it should: status 1, "Wayland display read error: Broken pipe".
  - Its unit, a copy that does not follow the session, started it again a second later. That second process left a core dump.
  - The start after it worked.
  - The same step passed in the two runs before and in the one after with newer builds, so it is rare.
  - What it is not: a start with no compositor at all. On the test PC Files' unit was started 91 times with none there, and each ended with status 1 and one line that says why.
  - So the compositor was going or coming at that moment. T1522's result names two threads, read in the code and not run, that could still be reading as the renderer closes its display.
  - As installed, Files' unit follows the session, so a person hardly meets this. An app started by hand or from a terminal could.
- 2026-12-26T06:18Z assigned: t1583-start-crash
- 2026-12-26T06:18Z started
- 2026-12-26T06:18Z Plan sent to the coordinator; waiting for the answer. Branch kit/t1583-start-crash from d0e599137.
- 2026-12-26T06:22Z kit-coordinator: go, with counts only in public, moments by the app's marks, stacks on the build machine only. Script starts_gone.py pushed (01792d5a2). Hosted: gh-51908663327 (long) and a short shake-out.
- 2026-12-26T06:27Z Brought about on arm64 (gh-51908675935, 418 starts): SIGSEGV or SIGABRT on the app's JavaScript thread in about 4% of starts, and some named-window apps that never end. A planted fault is seen. Stacks being taken on the build machine (20261226-062658-e6e5).
- 2026-12-26T06:40Z Build machine 20261226-062658-e6e5: 2241 starts, 149 faults: the app's JavaScript thread dies by SIGSEGV or SIGABRT, and some starts never end with the main thread running (mostly Files). First stacks came out empty (my parser); running again.
- 2026-12-26T06:47Z Causes from stacks, told to the coordinator. A: a start error ends the process with exit() while Node's worker is still starting. B: a start can spin for ever in the renderer's event loop, which drops the connection's error.
- 2026-12-26T06:49Z Where our apps end a process with exit(), and whether the app's thread can be starting there:
  - backend-rune lib.rs, a start error or lost display (rune's App::run): yes. Changed to _exit(1).
  - renderer's fast exit (quit, last window): already _exit.
  - closing.rs, shell.rs, busy.rs, start-failure.mjs (exitNow): already _exit.
  - launch.mjs, hand-over to the first process, claim refused: before the worker is made. No.
  - launch.mjs after host.run returns (process.exit in JS): Node stops its workers first. No.
  - renderer die() for a bad backend flag: before the loop; with try_run it now comes back as an error and goes the same _exit(1) way.
  - The renderer's four other loops (session lock, transient wire, teardown, clipboard) all end on the error: each dispatches and returns on a failure before it asks for a read again. Only winit's loop goes in the patch.
- 2026-12-26T07:09Z Both repairs on kit/t1583-start-crash (599791d80), verified on the build machine (20261226-064931-8614, arm64, renderer built with the proposed patch):
  - starts: 3171, 887 while still starting, 0 faults. Before: 149 faults in 2241.
  - compositor-gone: all 18 cases pass.
  - main's lib.rs put back: the early cases fail (SIGSEGV, SIGABRT).
  - patch left out: the starting cases fail (apps still running).
  - The starting cases stay red until the renderer's pin holds the patch.
- 2026-12-26T07:09Z checked: The crash is brought about in a check: starts of an app while its compositor goes away and comes back, many times
- 2026-12-26T07:09Z checked: With the repair none of them ends by a signal
- 2026-12-26T07:12Z The two new cases alone, both repairs: 6 of 6 PASS in 5.9 s (20261226-071031-0073), under the 40 s a part allows.
- 2026-12-26T07:12Z assigned: kit-coordinator
- 2026-12-26T07:12Z Read and accepted by the coordinator, code and check. The renderer's patch goes on our fork and into the pin with the next build (the twenty-fifth); the workflow's x86_64 and macOS runs are read there.
- 2026-12-26T07:43Z In the next build's branch, kit/joint-cc, with the renderer's repair; the tree is being compiled.
- 2026-12-26T08:44Z done

## Result

On main in 043999e07 and 6fef9b629: an app that starts just as the desktop goes away ends with a status of its own and says why; kit run 51917766697 and desktop run 51917092449, read job by job.
- There were two faults. In one the app crashed as it took its connection down in the wrong order, in the other it turned for ever without a desktop.
- Two new cases of the check compositor-gone hold both.
- Not shown: that the crash once seen on an image was this one.
