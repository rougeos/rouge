---
id: T2418
title: macOS 27: one test of the web view's line waited ten seconds
status: done
owner: t2418-web-door
area: kit
created: 2026-12-28
updated: 2026-12-28T17:17Z
parent: T2365
---

## Goal

In the 63rd build's early run, one test of 48 was red on macOS 27: `what_waits_at_the_door_holds_nobody_up` in `kit/crates/web/src/line/ports_tests.rs`. It has five seconds and took ten, which is the longest that a start waits (run 52318696670, job macos-27).

The build changes nothing there, and `main` was green on macOS 27 five times in a row on the same day.

If the ten seconds can also be met outside a test, a person would wait that long for a web page to begin.

## Done when

- [x] The cause is known: a slow test computer, or a start of the engine's program that can wait its whole ten seconds
- [x] The test held in 30 rounds on macOS 27, beside other work

## Log

- 2026-12-28T15:28Z assigned: t2418-web-door
- 2026-12-28T15:28Z started
- 2026-12-28T15:31Z By reading: the 10.01 s in the red job is not a start's wait. It is the 10 s linger of the test's slow-to-close connection (slow_to_close). In the third start of the test (a program that ended at once) the door goes to a closing thread before the test drops its own hold on that connection; when that thread is quicker, the test's thread closes it itself and waits. A trial job on macOS 27 is started to measure it.
- 2026-12-28T15:44Z Measured on macOS 27.0.1, 3 busy processes on 3 processors (run 52326648730, one job). The test as it was: 1 red in 3000, 10.0039 s, all of it in the third start (the first two done at 0.97 ms). With the test's thread held 100 ms after each start: red in 8 of 10. The waiting is the test closing its own slow file; an app holds no such thing, so no page waits.
  - Repaired test (it lets go of the file inside the start, while the message still holds it): 0 red in 3000, 0 in 30 with the thread held, 0 in 40 of the crate's whole library tests. It still catches the code closing on the caller's thread (5 of 5 red, two ways of putting that fault in).
  - The job itself is red: two of my script's expectations were too strict (10 of 10 held, and 9.5 s at least; one fault round took 5.1 s, still over the test's 5 s limit).
- 2026-12-28T15:44Z checked: The cause is known: a slow test computer, or a start of the engine's program that can wait its whole ten seconds
- 2026-12-28T15:44Z checked: The test held in 30 rounds on macOS 27, beside other work
- 2026-12-28T15:45Z For later: a close set to linger 10 s was once seen to end at 5.1 s (run 52326648730, one fault round of 5). The tests with slow_to_close allow 5 s, so if one of them is ever red again, or misses a fault, begin there.
- 2026-12-28T17:17Z done

## Result

On main with the 64th build (642944739). The web view's test on macOS 27 no longer waits ten seconds.
