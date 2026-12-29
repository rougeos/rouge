---
id: T2513
title: The twenty-fourth joint branch: what goes in, and its whole check
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T10:50Z
---

## Goal

Test the next finished pieces of the base system together, in one long run, and bring the desktop's sixty-eighth version into the image.

**What is ready**

- The microphone stays shut until the person says yes to that app (T2299).
- A folder at its end gets what room is left on the disk (T2479).
- Restart and Shut Down on the sign-in screen, the service's half (T2455).
- Which of a person's apps holds a disk, as a library (T113).
- The kernel's options for routes on the PC (T1917).
- Two corrected checks: what the Wi-Fi helper is refused (T2201), and an app store without a network (T1987).

**What joins if it is read in time**

- Two people at one external disk (T2305).
- The boot loader built by us (T2351), and the first stage of installing beside a system that is there (T1619).
- The sign-in screen's side of changing between people (T1940), and the administrator's password at the desktop (T878).
- The stick's own screen for the installer's pages (T2512).

A piece whose own run is red comes out again.

## Done when

- [x] The accepted pieces are merged, one merge each, and every local check is green
- [x] The desktop's pin is moved, with what the base has to do for it
- [x] Every piece that needs an image run of its own has a green one, or is out again
- [x] A full run on the branch's head is green, and the branch is on main

## Log

- 2026-12-29T02:16Z started
- 2026-12-29T02:16Z The seven accepted pieces are merged on the head of the twenty-third, one merge each, and main after them. None of them conflicts.
  - Next: reading where two pieces meet, then every local check.
- 2026-12-29T02:27Z Seven pieces and main are on the branch, locally, and every local check is green.
  - Sources 42 of 42; the account service 461 tests, the apps service 169, the others 189, none failed; Kit's service tests 520; clippy names nothing on new lines.
  - One fault found by reading: two pieces had each added two checks to the sound test G24, and both had written the same number. It counts 14 now.
  - Not run on a machine yet: the new kernel, the full folder's rule in the accounts tests, and the sign-in screen's restart in LV2.
- 2026-12-29T02:27Z Correction of the entry before: the other five crates have 195 passing tests, not 189.
- 2026-12-29T02:28Z The kernel's options leave this branch and get one of their own: a changed kernel is built for an hour and a half in every run until main has it, so it lands alone. The branch is made again without it; it was never pushed.
- 2026-12-29T02:37Z base/joint-24 stands again without the kernel: 226889b0ec, local. No merge had a conflict, and against the old head only the kernel's eight files are gone. The source checks pass: 38 on the Mac, all 42 on Linux.
  - The kernel's options have their own branch, base/kernel-24: cca958bf20, local, ready for a full run once the twenty-third is on main.
  - F14's repaired check is green on main's image (run 52430313846), so it stays in.
  - The stick's own screen (T2512) merges without a conflict. It waits for the desktop's 68th version.
- 2026-12-29T02:44Z The second part of Restart and Shut Down on the sign-in screen (T2455) is in base/joint-24: eb83b1ced8, local, no conflict.
  - The source checks pass, 38 on the Mac and all 42 on Linux, and so do the leave service's 46 tests.
  - Its test LV2 has not run on an image yet, so its rows are the first thing to read in the branch's own run.
- 2026-12-29T02:50Z The kernel's own branch has the repaired checks of F14 and NW24 now, so that a red one there is the kernel's: base/kernel-24 at 9937626dec, local.
  - Of code only those two tests changed. The source checks pass, 38 on the Mac and all 42 on Linux.
- 2026-12-29T04:30Z The branch is put together locally: the desktop's sixty-eighth version, external disks, full folders, the microphone, the installer's screen. Still to come in: the repaired test O37 (9fb884a33d), the image's checks as a tool of their own (T1499), and the twenty-third once it is on main. Then its full run.
- 2026-12-29T04:30Z base/joint-24 is assembled at 5fc1b18401, local. New in it: the twenty-third as it stood at b58ba7542b, the desktop's 68th version, two people at one disk (T2305), the stick's own screen (T2512), and own-elements with one element a line (T1389). No merge had a conflict.
  - The source checks pass, 39 on the Mac and all 43 on Linux, and so do the tests of nine crates. No image has been built from it yet.
  - Two tests of the desktop's package need a quiet Mac. A third waits for the desktop's copy of the disk examples, its planned last step (T2421).
  - Handed off. Next come the twenty-third's new head, once it is on main, and base/lint-images (T1499).
- 2026-12-29T04:35Z The first full run has started: 52449855772 (118d92d3b6). It holds the twenty-third's last head, the repaired test O37, and the image's checks as a tool of their own (T1499). check-sources: 39 of 39 on the Mac, 43 of 43 on Linux.
  - It runs beside the twenty-third's, so that a new desktop version is built now and not after that landing.
- 2026-12-29T05:03Z assigned: os-coordinator
- 2026-12-29T05:03Z The first full image run is going: 52449855772. The coordinator reads it.
- 2026-12-29T06:43Z The first full run of the twenty-fourth: 64 jobs right, 4 test jobs wrong (run 52449855772).
  - Three were the tests' own: two lists that did not know the desktop's newest version, a held sign-in counted as slow, and a listener that began too early. Repaired.
  - The fourth, a text on the installer's stick, is being looked into. Then a second full run.
- 2026-12-29T08:51Z checked: The accepted pieces are merged, one merge each, and every local check is green
- 2026-12-29T08:51Z checked: The desktop's pin is moved, with what the base has to do for it
- 2026-12-29T08:51Z checked: Every piece that needs an image run of its own has a green one, or is out again
- 2026-12-29T10:43Z Image 24 is published: main's full run is green (52484587034, 78 jobs). It runs on the test PC: 18.1 s to start, no failed service. The reports of the image's checks differ from image 23's only where they should.
- 2026-12-29T10:44Z done
- 2026-12-29T10:50Z checked: A full run on the branch's head is green, and the branch is on main
