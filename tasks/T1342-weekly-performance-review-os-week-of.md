---
id: T1342
title: Weekly performance review, OS: week of 2026-12-24
status: done
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T22:12Z
---

## Goal

The week's look at what is slow, in the build system and in the product, due by 2026-12-28. It ends in a ranked list of cuts, each with its measurement.

Already measured and waiting for it:
- The Mac, 2026-12-24 08:36Z: 98 % busy, half of it system time, the disk at 400 MB/s. Two agents were each sealing a test image for a virtual machine. One sealed disk for each commit, shared by clone, would save most of it.
- A service unit that breaks a rule is found 43 minutes into a run, by the step after the build. The same check on the unit files in the lint job would find it in 4 minutes.
- The accounts part O takes 30 to 40 minutes against 21 to 28 before.
- A branch's run beside a run of main with a new desktop pin compiles everything again by itself.
- The time from an update's restart until the machine is back: to be read on the test PC at its next update (left over from T092).

## Done when

- [x] Each point above is measured again or dropped with its reason, and the machine's own times are beside last week's
- [x] The ranked list is in the repository, and what is worth doing is a task

## Log

- 2026-12-24T08:37Z reworded the goal; it was:
  - The week's look at what is slow, in the build system and in the product, due by 2026-12-28. It ends in a ranked list of cuts, each with its measurement.
  - Already measured and waiting for it:
  - The Mac, 2026-12-24 08:36Z: 98 % busy, half of it system time, the disk at 400 MB/s. Two agents were each sealing a test image for a virtual machine. One sealed disk for each commit, shared by clone, would save most of it.
  - A service unit that breaks a rule is found 43 minutes into a run, by the step after the build. The same check on the unit files in the lint job would find it in 4 minutes.
  - The accounts part O takes 30 to 40 minutes against 21 to 28 before.
  - A branch's run beside a run of main with a new desktop pin compiles everything again by itself.
  - One password change after an update, from the start to being back: to be read on the test PC at its next update.
- 2026-12-24T08:56Z The Mac again, 08:56Z: 30 GB of swap in use of 32, 200 MB of memory unused, 7.6 GB compressed; one test machine of 4 GB runs and a second would not fit. The build machine there and the machines for tests share 32 GB with everything else, so agents take turns: at 08:56Z three wait for one machine (T1321, T1308, and T1347 after them).
  - To look at: which of these trials a hosted arm64 runner could do without a virtual machine, and what the lab PC could take over at night.
- 2026-12-24T09:44Z Another check that spoke too late: a new element in none of the cache lists (T905) was found 90 minutes into its run, though the check needs no image.
  - Every such check now also runs in "lint (sources)", in the first minute of a run.
- 2026-12-24T18:18Z On the test PC the machine area takes 1.2 s of the start in place of 0.36 s, in both starts of today's image (1.20261224.4997). The whole start is as long as before, 16.1 s, since other things run at the same time.
  - The wait ends at the moment the graphics driver has finished loading. To be read: what of the two waits for the other, and whether the start gets shorter without it.
- 2026-12-24T18:38Z The desktop's memory after use: 338 MB untouched, 415 MB after about an hour with apps opened and closed. The shell alone goes from 117 to 190 MB. To be asked of Kit: is that a cache with a bound, or does it go on growing?
- 2026-12-24T18:39Z Of the shell's 73 MB more after use, 46 MB are pages of the graphics driver's code that only the shell has touched, 16 MB the scripts' heap, 8 MB the C heap. The first is asked of Kit.
- 2026-12-24T18:45Z Corrected: the desktop does not grow by 77 MB with use. The 415 MB were read in the first session after an update, when the graphics driver compiles everything anew, and T809 says not to read then.
  - A fresh session: 333 MB untouched, 336 after the launcher's first opening, 344 after 20, 346 after 100. Nothing to do.
- 2026-12-24T18:49Z The build system, read from the last 24 green runs of the images (12-24, 04:00 to 12:30Z):
  - A full run on a branch takes 45 to 60 minutes without a new desktop, 70 to 90 with one. Main's takes 77 to 80; the one of 132 minutes had waited 55 for the run before it.
  - No job waits for a computer: each test group starts within 20 seconds of its image.
  - First cut: from the end of the image to the last test it is 25 minutes, set by nine groups of 20 to 25 minutes. The accounts' five hold 89 minutes of tests and 5 to 6 of preparing each; in eight groups the last would end after about 17.
  - Second cut: on x86_64 about 8 minutes go into bringing the caches in before anything is built, on aarch64 about 4.
  - Third: a new desktop compiles the renderer for 12 to 18 minutes, once on the branch and again on main. Joining several builds of the desktop in one pin, as done since 12-24, is what helps.
  - Not worth anything: the products' job idles for 24 minutes beside the image's; nobody waits for it.
- 2026-12-24T18:52Z The product, read on the test PC (image 1.20261224.4997). The machine area is not slow: the security chip answers in 0.2 s. At every start there is a stretch in which no program gets anything done, and its unit waits in it like all the others.
  - It begins when the graphics driver begins to load, and ends when that has finished. It was there before the machine area's change as well.
  - Loading the driver again on the running system, also with empty caches, holds up nobody: programs start, files are read and written, nothing over 40 ms. So it belongs to the start.
  - Next: a record of the start itself, of who waits where in the kernel. A task of its own if the first look shows a cause that is ours to change.
- 2026-12-24T18:52Z The Nvidia image carries 114 MB of firmware for the other driver of those cards, which that image never loads (its settings say so, D160). The base image needs it. To be cut from the Nvidia image alone, if its layers can still be shared.
- 2026-12-24T19:12Z Beside the list above: a changed kernel costs every run an hour until main has built and saved it. Five runs did so at once on 12-24. Logged with its way out on T1491.
- 2026-12-24T19:47Z The test PC's own times beside last week's (image 1.20261224.4997, today's kernel options not in it yet):
  - Start: 16.1 s, of which the firmware takes 9.6. Ours: 6.5 s, against 5.8 on 12-17 (kernel and initramfs 1.9 against 2.4; the rest 4.1 against 2.8). The part that grew holds the stretch at the graphics driver, and the signing in of the test account.
  - At rest with the desktop, Tasks and one more window: 1.7 GB used of 31.8. The system's services hold 63 MB of their own; 26 MB of that is the firmware updater, the next is 5.
  - Modules 101, services running 49, none failed. 600 wake-ups a second with the desktop on and nothing done.
  - New for the list: the firmware updater is started every hour, all day, to look for a newer catalogue, and reaches 235 MB for a moment each time. Once a day would do.
- 2026-12-24T19:52Z The stretch in the middle of the start in which everything waits is explained as far as a running machine can show it: other kernel modules may not finish loading while the graphics driver wakes the card. The kernel has a switch for it, and with it the wait is gone in the trial. A task of its own now, with a record of a real start as its first step.
- 2026-12-24T20:01Z Memory in huge pages (always or only where a program asks): it can be switched while the system runs, so it needs no build. To be read on the test PC in turns, at least six rounds, with the painter's own bench and one small script for the image's Node (T905's agent worked out how). The Mac is read apart, its huge page is 32 MB.
- 2026-12-24T21:16Z The test PC on main's image of 133b1f72b, with the new kernel: a start takes 16.1 to 16.3 s, as before (16.1). No unit failed.
  - Huge memory pages, tried live in alternation, four rounds each: with `madvise` in place of `always` the session with three apps holds about 15 MB less (383 against 397 MB), and two small programs take the same time. Too little to change it for; a browser or a large build was not measured.
- 2026-12-24T21:58Z checked: Each point above is measured again or dropped with its reason, and the machine's own times are beside last week's
- 2026-12-24T21:58Z The week's list is written, os/docs/perf-review/2026-12-24.md, and goes to main with the next change of texts.
  - Two of the points it started from are done since: one sealed test disk for each image, and the checks that need no image in a run's first minute (T1347).
  - The largest loss of the week was the seven hours at the usage limit, not a slow program.
  - Four small cuts in the image are one task, T1508. Large memory pages and the products' idle job are not worth a change.
- 2026-12-24T22:12Z checked: The ranked list is in the repository, and what is worth doing is a task
- 2026-12-24T22:12Z done

## Result

The ranked list is in os/docs/perf-review/2026-12-24.md, each point measured again. What is worth doing is a task: the start that waits for the graphics card (T1495), the shorter full run (T1491), the two seconds at each start of the desktop (T1505, with Kit), and four small cuts (T1508).
