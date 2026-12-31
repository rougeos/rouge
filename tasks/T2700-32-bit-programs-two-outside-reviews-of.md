---
id: T2700
title: 32-bit programs: two outside reviews of the translator
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-31T04:34Z
parent: T1954
---

## Goal

The owner chose on 2026-12-29 to carry on with the translator for 32-bit programs (T1954). Its first step is two outside reviews of the code.

They ask one thing above all: can a hostile app do more with the translator than without it? If that is so and cannot be closed, the work stops.

## Done when

- [x] Both outside readers have read each part of the translator
- [ ] Every point is judged; what can harm more than the app itself is repaired, with a test seen red without the repair
- [ ] The owner gets the result in a few plain sentences, or the reason to stop

## Log

- 2026-12-30T03:25Z started
- 2026-12-30T03:31Z Reading prompts ready: seven parts, 47 to 93 KB, in build/reviews/joint/tr32-1 to tr32-7 (local).
  - No reader started. The writer's own unverified notes are in build/t2700/own-notes.md.
- 2026-12-30T04:06Z The first outside reader has read all seven parts, the second four of seven so far. An agent now checks each point against the code and repairs what is true.
- 2026-12-30T04:06Z The points of both readers on the first parts are being checked against the code; repairs go to a branch of their own.
- 2026-12-30T04:58Z Every point of both readers is judged. Review points repaired on base/translate-32-points, each with a test except one.
  - The translator's tests are green on a hosted runner; command line programs, a launcher, a game and Windows programs on a test image ran as before, at the same speed.
  - For the coordinator to read.
- 2026-12-30T04:58Z assigned: os-coordinator
- 2026-12-30T04:58Z Both outside readings are judged, and eight faults in how programs run are repaired, on a branch.
  - The launcher (30 starts), a free game for Linux and for Windows, and four Windows programs still start and draw. The speed is the same.
  - Not tried: Steam itself, a 3D game, sound, a controller.
  - Left: the coordinator reads the repairs, then the merge into the image after the M1 laptop's needs. The translator stays switched off.
- 2026-12-30T05:50Z The repairs after the two outside readings are read and accepted. They go into image 33. Before people use it: the repairs read once more, a check on an image, a switch for each app, and 3D, sound and a controller tried.
- 2026-12-31T04:34Z checked: Both outside readers have read each part of the translator
