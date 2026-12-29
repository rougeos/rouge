---
id: T1936
title: Spinner: the still ring over a stuck window fades with Reduce Motion on
status: done
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-28T22:49Z
parent: T1609
---

## Goal

While a window does not answer, the compositor draws a turning ring over it. With Reduce Motion on, the ring stands still, and it appears and goes at once.

It should fade in and out in its place, as our other signs do with Reduce Motion on (kit/docs/motion.md: fades of at most 180 ms).

Found while the standard spinner was made (T1609).

## Done when

- [x] With Reduce Motion on, the ring over a window that does not answer fades in and out in its place, and does not turn
- [x] A check sees the fade, and sees no turning

## Log

- 2026-12-28T19:32Z started
- 2026-12-28T19:32Z t2315-between-people: begun, on kit/t1936-still-ring from kit/joint-65.
  - kit-coordinator (#16992): the ring stands still, with one fade in and one fade out of 180 ms, and nothing runs in between.
- 2026-12-28T19:54Z t2315-between-people: built (Ring in src/frames.rs) and run in gh-52370345397 on 4ec9181: 580 unit tests and clippy both ways are clean.
  - With Reduce Motion on the ring comes and goes by a fade in its place on both renderers, does not turn, and no frame is drawn while it is there.
  - Two lines of the check were red by the check's own arithmetic (the test painter's ring covers what is under it). Repaired, and running again with four faults as gh-52373224058.
- 2026-12-28T20:10Z started
- 2026-12-28T20:10Z t2315-between-people: Built, and proved on a hosted machine (gh-52373224058, arm64): with Reduce Motion on the ring stands still over a window that hangs, and has one fade of 180 ms as it comes and one as it goes, in its place. Nothing is drawn between the two.
  - The step 'stuck': 53 of 53 lines on pixman and on GLES, seven of them new. In the middle of each fade the ring is at half its strength, the same pixels as before and after; the fades go by 9 to 10 pictures; 0 pictures in 400 ms while it stands.
  - Four faults put back, each caught: no fade, a ring that turns, pictures drawn while it stands, the dark layer that stays behind.
  - 580 unit tests and clippy both ways clean (gh-52370345397).
  - One commit on today's main: 0b68bcec5 on kit/t1936-still-ring. Its whole desktop run on both processor types is started.
- 2026-12-28T20:12Z Read by the coordinator and accepted (0b68bcec5); it goes with the 66th build if its whole run is green in time, else with the 67th.
- 2026-12-28T20:31Z t2315-between-people: The whole desktop run of 0b68bcec5 (52376095181), read by its lines: all 8 parts of the compositor on arm64 green, the portal, touchpad and virtual card too; on x86_64 7 of 8 parts and the 580 unit tests.
  - Two jobs were red, neither by the ring. The unit tests on arm64 judged nothing: fetching the sources ran into its limit of 5 minutes.
  - In x86_64's part 5 one line of T2425 is off by one: at rest 8 signs of life in 2 s, 6 of them by a timer, where the check allows one by anything else. On arm64 the same line is green with 7 and 6.
  - Both jobs are started again.
- 2026-12-28T20:32Z The whole run is green in every part of the compositor on arm64 (52376095181). Joined for the 66th build of the desktop; two jobs that were red for other reasons run again.
- 2026-12-28T20:46Z checked: With Reduce Motion on, the ring over a window that does not answer fades in and out in its place, and does not turn
- 2026-12-28T20:46Z checked: A check sees the fade, and sees no turning
- 2026-12-28T20:46Z t2315-between-people: The whole desktop run of 0b68bcec5 (52376095181) is green on both processor types: 8 of 8 parts and 10,233 lines on each, 580 unit tests, no red line.
  - The two jobs started again are green too. The line of T2425 on x86_64 reads 7 signs of life, 7 of them by a timer, this time.
  - Nothing is left here; it is on the branch of the 66th build.
- 2026-12-28T22:00Z blocked: Done and on the tree of the 66th build; it waits for the landing alone.
- 2026-12-28T22:48Z unblocked
- 2026-12-28T22:49Z done

## Result

On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28.

With Reduce Motion on, the ring over a window that hangs fades in and out in its place.
