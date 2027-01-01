---
id: T2354
title: Dev environments: the Terminal shows every one, and its sessions keep running
status: done
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-30T14:39Z
parent: T826
---

## Goal

Our Terminal opens shells in any environment, and closing a window leaves the session running.

It waits for the environments, and for the answer whether we build zmx, which needs the Zig compiler.

## Done when

- [x] Start, detach, attach again from a second window, and end a session
- [x] What comes back matches what was on the screen, history included
- [x] A window hears the size in force, where the repeated text ends, and that a session ended

## Log

- 2026-12-29T18:23Z started
- 2026-12-29T18:23Z Started the third piece of the environments' service: sessions that go on when the window closes. Plan written first.
- 2026-12-29T18:27Z The holder of a session is written and its 18 tests pass on a Linux machine: replay of the screen and history, two windows and sizes, endless output, a window that stops reading, ending.
- 2026-12-29T19:37Z Terminal sessions are built on a branch: they go on when the window closes and come back with their history. Tried with real containers on a Linux machine; not on an image. The Terminal has no way in yet. Two outside readings are still due.
- 2026-12-29T19:37Z Coordinator: the third piece is on base/env-sessions (71ad4b41d9): programs in a development environment keep running while their window is closed, and a second window attaches with the history.
  - Seen in real containers: detach, attach again, sizes, end, restart of the service, sign-out.
  - The holder is our own and not zmx, which the spec had chosen after a trial. It may stay if it passes that same trial, cell by cell against tmux. If not, zmx takes its place.
  - Not seen yet: all 34 rows in one run, an image, x86_64. Both outside readings come before it merges.
  - No app reaches the socket yet, Terminal neither. That way in is a piece of its own, with a check of the caller.
- 2026-12-29T20:32Z Coordinator's condition met: our session holder went through the trial that zmx went through, and after one small repair (the cursor after a full-screen program) no cell differs. It falls short of zmx beyond the trial: fewer lines of heavily coloured history, and a fixed status line after very long output.
- 2026-12-29T20:33Z The trial against zmx is read by the coordinator: ours stays, it differed in no cell on the trial's programs. Both outside readings run now; the spec is changed when it lands.
- 2026-12-29T20:43Z Both outside readings are judged by the coordinator. Review points are being repaired, in two pieces.
- 2026-12-29T20:46Z Began the repairs of the review points in the holder and the sessions service.
- 2026-12-29T20:48Z Review points on what an attaching window is given: the new reading of the output is being written and tested
- 2026-12-29T20:53Z Review points repaired in the holder and the sessions service, each with a test seen failing first; unit and session tests pass, clippy clean. Next: what a stop and a sign-out send to a program in a session, then the image run.
- 2026-12-29T21:07Z Committed and pushed to base/env-sessions; a stop now asks each program in a session with the signal it takes. Next: the whole environments test with image 29 on a hosted x86_64 runner.
- 2026-12-29T21:08Z Review points on the replay repaired on base/env-replay: unit tests, clippy and source checks pass, and the comparison against tmux gives the same rows as before. Not merged yet
- 2026-12-29T21:09Z Coordinator: what a window gets when it attaches is now a list of what is known to draw, and nothing else. Read and accepted; the 11 comparisons with tmux still have no differing cell. The holder's half is still being repaired.
- 2026-12-29T21:13Z Both halves of the repairs are merged on base/env-sessions; the trial against tmux still differs in no cell. The whole environments test now runs with image 29 on a hosted x86_64 runner.
- 2026-12-29T22:03Z On x86_64 all unit and session tests pass. Running the environments test on the product image needed set-up in the test machine (its own units, its home and account service); run again with that.
- 2026-12-29T22:52Z Review points repaired and the replay merged in (base/env-sessions a4e8a6431d). The whole environments test passed on x86_64 with image 29 (run 52628965296). Handoff is up to date.
- 2026-12-29T22:54Z Coordinator: the repairs are read and accepted (base/env-sessions 1f3db0e7bd). The session holder's loop was rewritten, so it goes to a second reading by both outside harnesses before it lands.
  - The test of 35 parts passes on an x86_64 image. It still needs a machine prepared for it, so it is not yet one of the image's regular checks; that is the next piece.
  - Not shown yet: our Terminal attached to such a session.
- 2026-12-29T23:20Z Second round of review points: repaired in the holder, the service and the engine's life, with 17 new cargo rows red before and green after on arm64; image rows EE36 to EE38 written, x86_64 run next.
- 2026-12-29T23:27Z Review points repaired at 37b08b4a1a: 86 cargo tests and clippy green on arm64, the tmux trial again differs in no cell; x86_64 image run started (run 52636718436).
- 2026-12-30T00:39Z Image rows on x86_64: EE1 to EE37 passed (run 52636718436); EE38 had a fault of its own, was rewritten (a83d4efe41) and passes alone (run 52642571767). Ready for the coordinator to read.
- 2026-12-30T00:40Z checked: Start, detach, attach again from a second window, and end a session
- 2026-12-30T00:40Z checked: What comes back matches what was on the screen, history included
- 2026-12-30T00:40Z checked: A window hears the size in force, where the repeated text ends, and that a session ended
- 2026-12-30T00:40Z The third piece is read and accepted, and is in image 31. A program in a development environment keeps running when its window closes, and comes back with its history.
  - Our own holder keeps the sessions, not zmx: in the same trial against tmux it differed in no cell.
  - On an image, x86_64: all rows pass. On arm64 the units' tests and the stop's row pass.
  - Stopping an environment now gives a shell's programs time to save.
  - Left: a real Terminal has not attached yet.
- 2026-12-30T01:39Z Finished and merged into the branch of image 31. Nobody works on it now; it waits for that image's full run.
- 2026-12-30T03:19Z Built and accepted; it waits in image 31, which goes out for its full run once image 30 is on main.
- 2026-12-30T04:36Z Image 31 has gone out for its full run, after every local check passed.
- 2026-12-30T05:40Z Two session tests failed once each on loaded arm64 builders; reproducing them 200 times under load on branch base/session-timing.
- 2026-12-30T06:06Z The two session tests that failed on slow machines are at fault themselves, not the program that holds the sessions: both were made to fail on purpose. They are being repaired.
- 2026-12-30T06:20Z Session test timing repaired on base/session-timing (0fb89a35c3): the causes were in the tests, not the holder; on hosted arm64 the two tests fail 0 of 200 under load, the forced cases pass, and the whole file passes 6 of 6 on one processor (two further tests of the same kind repaired).
- 2026-12-30T06:20Z Four session tests repaired, each shown to fail before and to pass after on a slow machine; the program that holds the sessions is unchanged. In image 32.
- 2026-12-30T07:03Z In image 31 after all: one of the four repaired tests failed again in an early build of the old code on arm64. Image 31's run has the repair.
- 2026-12-30T14:39Z done

## Result

On main with image 31 (302c7af90c); every test of its full run is green (52733309392).
