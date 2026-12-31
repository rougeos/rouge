---
id: T2616
title: The twenty-eighth joint branch: what goes into it, and landing it
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T18:12Z
---

## Goal

One full round for several finished pieces, as with the images before it.

In it so far:

- a Windows on another disk in the start-up list (T2493)
- the tests for links that an app opens (T2055), and the trial of Files with external disks (T2031)
- two callers of our services that ask once more while a service starts anew (T2574)
- the translator for 32-bit programs, in the test image only and switched off (T2408)

Waiting for something before they go in: screens in the list of sound outputs (T2478, with Kit's T2614), and the maker's name at an app's first start (T2599, once the published app list is new).

## Done when

- [x] A full run is green, on both architectures
- [x] It is on `main`, and the coordinators whose work it touches are told

## Log

- 2026-12-29T13:58Z In the branch now: the disk list's rows, files on trial images, Windows on another disk, small files, the bus limits, the folder move, crash reports, development environments' engine, the translator after its reviews (off), and the maker's label. It is pushed when image 27's builds are through.
- 2026-12-29T13:59Z Pushed: the full run has begun. It builds everything from the desktop's new folders for the first time.
- 2026-12-29T14:46Z Image 27 goes to main together with this one. Its first full run was red in five parts; all were the tests' own, behind two changes of the image or too early by a moment. They are repaired here.
- 2026-12-29T15:21Z The first build of this image failed at one element, which builds on PCs only and lacked a tool in its sandbox. It is repaired, and what was already built is kept. The full run starts when the other architecture's build has ended.
- 2026-12-29T15:33Z The full run of image 28, with all of image 27 in it, has started.
- 2026-12-29T16:35Z The full run is in its tests. One row is red so far, about a router that is away for three minutes: the test counted a step from before the router went away. Repaired in image 29; that one job runs again when the run has ended.
- 2026-12-29T16:53Z The full run has ended: five groups were red, each through a fault of its test and none of the image. All are repaired, and a second full run is going.
  - The place in the console's record was counted in bytes and used in letters, so the beginning of some records was lost. This was in ten places of the tests.
  - One test overwrote a name that the whole suite uses; that now stops the suite at the start.
  - A window that was to be pressed lay behind two others, a script was looked for in the wrong folder, and two rules were too strict.
- 2026-12-29T17:25Z started
- 2026-12-29T17:25Z Second full run: 12 jobs done, 54 going, none red at 17:25Z.
- 2026-12-29T18:12Z checked: A full run is green, on both architectures
- 2026-12-29T18:12Z checked: It is on `main`, and the coordinators whose work it touches are told
- 2026-12-29T18:12Z Images 27 and 28 are on main (5388602ded). Image 28's second full run is green; one row had to be repeated, because its test read the log too early. That test and two others are repaired in the same landing. The coordinators are told.
- 2026-12-29T18:12Z On main with images 27 and 28 (5388602ded), after a green full run on both architectures.
- 2026-12-29T18:12Z done
