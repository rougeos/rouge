---
id: T2622
title: The twenty-ninth joint branch: what goes in, its run and its landing
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T23:17Z
---

## Goal

What is ready after image 28 goes together in one branch, is built once and lands when its full run is green.

Expected in it: the desktop's 73rd version with the licences (D477), the choice of a screen's sound output (T2478), the choice of the system that starts (T2351), and what the agents hand over meanwhile.

## Done when

- [x] The full run is green
- [x] It is on main, and the coordinators of the desktop and the apps know what changed

## Log

- 2026-12-29T15:33Z Image 29 now holds the desktop's 73rd version, the base's licences, the start list entry, speakers and screens of one card at once, and the new names for the development version. It is being checked; a few pieces are still to come.
- 2026-12-29T17:00Z Image 29 is whole on the coordinator's side: 28 with its repaired tests, the desktop with the installer's words, the screen reader after its outside readings, dev environments that end gently, and the storage change. All source checks pass and both architectures resolve. The full run starts when the first build has been saved.
- 2026-12-29T17:25Z started
- 2026-12-29T17:25Z The first build is still making its three images; the full run starts when they are saved.
- 2026-12-29T18:34Z The first build is green on both processors. Image 29 is complete and its full run has started, tests included.
- 2026-12-29T20:05Z The full run 52586903756 is green in every group but one, where one check of G24 (sound) was red. The product did what is asked.
  - The test's own sum did not know two rows that came with T2478. Repaired; that group runs again alone (run 52603022981).
- 2026-12-29T21:14Z Main's own run of images 27 and 28: one red part, the installer's stick (I9). The test asked for the state once, just while the killed service was starting again, and that call is closed. The installer's own screen asked again and said the right thing. The test is repaired for image 30; the part is started again on main.
- 2026-12-29T22:10Z Coordinator: image 29's full run is green: 73 jobs, none red (52612449339). It waits for one rehearsal: this image renames the job that seals our images, and that job runs on main only, so it is tried on the branch first (52624414109), together with two repairs of main's last run.
- 2026-12-29T23:17Z checked: The full run is green
- 2026-12-29T23:17Z checked: It is on main, and the coordinators of the desktop and the apps know what changed
- 2026-12-29T23:17Z done

## Result

On main as c88231b504 (2026-12-29 23:15Z), with a green full run and a green rehearsal of its publishing. The coordinators of the desktop, the apps and the Mac work are told what changed. Main's own run publishes it.
