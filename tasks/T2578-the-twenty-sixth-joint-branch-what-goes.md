---
id: T2578
title: The twenty-sixth joint branch: what goes into it
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-30T04:10Z
---

## Goal

One image with what is ready after the twenty-fifth.

- The desktop's seventieth version, with what it needs from the base: the look of GTK, Qt and KDE apps (T2534), and the question whether it is really you, for every app (T2530, D475).
- One folder for temporary files, on the disk (T2546, D474).
- A disk that is still in use is not ejected (T2321).
- Sound outputs under names that people know, with their rows (T2477).
- The sound of a Mac laptop's speakers (T600).

## Done when

- [x] The branch has everything listed, its image groups are green, and then one full run
- [x] It is on main, main's run is green, and the test PC runs it
- [ ] What only a person can see is tried by hand on the test PC, with the desktop's coordinator

## Log

- 2026-12-29T10:05Z Desktop pin 321a7949e8 and its base pieces committed on base/joint-26 (not pushed): source checks pass on Mac and Linux; image not built.
- 2026-12-29T10:07Z The desktop's pin is on the branch with all it needs, read by the coordinator; the source checks pass. Pushed with its first groups: the images, the image checks, accounts, and graphics, play, questions and disks.
- 2026-12-29T10:19Z First run (52497626092): the source check is red on x86_64, from the updater's own test and not the updater: one case left a second call running, and the next case met it. The test now waits for it; 701 checks pass on Linux, four copies at once. It goes in with the next push; the images of this run go on building.
- 2026-12-29T12:25Z Image 26 does not land by itself. Its desktop is one version too old for a new answer of the disk service, which a test of the build found. All of it is in image 27, which has the newer desktop, so the two land together and one full round is saved.
- 2026-12-29T15:39Z Built and in image 28, whose full run is going. It closes when that image is on main.
- 2026-12-29T15:44Z The four tests that were red on image 27 are repaired and green in a run of their own.
- 2026-12-29T17:25Z Image 28's second full run is in its tests, none red at 17:25Z; the task goes on when that image is on main.
- 2026-12-29T18:12Z On main with images 27 and 28 (5388602ded). Left: main's own run, then the test computer.
- 2026-12-30T04:07Z main's full run is green in all 79 jobs; image 29 is published.
- 2026-12-30T04:10Z checked: The branch has everything listed, its image groups are green, and then one full run
- 2026-12-30T04:10Z checked: It is on main, main's run is green, and the test PC runs it
- 2026-12-30T04:10Z The test PC runs image 29, which holds this one.
