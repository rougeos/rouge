---
id: T2385
title: Joint branch 18: finished pieces of the base system, tested together
status: done
owner: joint-18
area: os
created: 2026-12-28
updated: 2026-12-28T19:13Z
---

## Goal

The eighteenth joint branch collects finished pieces of the base system, so that one long run tests them all.

It is put together locally on top of the seventeenth. Nothing of it is pushed before the seventeenth is on `main` and the coordinator says so.

- The first pieces: a Home of its own for every app (T2297), a server of ours that says whether the internet is there (T751), the password check's socket for our own sessions alone (T1940), an account added by an administrator (T1813).
- The desktop's fifty-sixth version, with the row of open apps (T2208).
- Further pieces follow as each is accepted.

## Done when

- [x] The accepted pieces are merged, one merge each, and every local check is green
- [x] The desktop's pin is moved, with what the base has to do for it
- [x] The coordinator has a list of each piece with its commit, its tests and what is noticed
- [x] A full run on the branch's head is green, and the branch is on main

## Log

- 2026-12-28T13:14Z On the seventeenth's local head: T2297 at 53732420e, T751 at 5e97c8dd2 (it holds the setup's check 66c84464c), T1940's socket at 68ebf2872, T1813's stage 4 at ec34d46fb. One merge each, local, not pushed.
  - The desktop's pin moves to 4c377e2b6, with the line for the row of apps. Its sources are being fetched.
- 2026-12-28T13:26Z The desktop's pin is moved to 4c377e2b6 in all 17 elements (b30f720cf, local), and the build now asks for the line of the row of apps.
  - The unit of the sign-in screen stays as it is: at this version the desktop would otherwise start whole on that screen.
  - The checks that run on the Mac are green on that commit: source checks 36 passed, 0 failed; harness 72 passed.
  - The accounts piece gets a newer commit: two image tests of it were red by the tests' own fault, and are being repaired on its branch.
- 2026-12-28T13:48Z The branch holds five pieces: a Home for every app, the check for the internet, the password check's socket, adding a person, and the Bluetooth service. The desktop is at its fifty-eighth version.
- 2026-12-28T13:48Z The first run goes on 6ac770055, without Bluetooth. The next head, with Bluetooth and Kit's client brought to the account service's new interface, is prepared locally and waits for that run.
- 2026-12-28T13:48Z checked: The desktop's pin is moved, with what the base has to do for it
- 2026-12-28T13:48Z checked: The coordinator has a list of each piece with its commit, its tests and what is noticed
- 2026-12-28T13:50Z checked: The accepted pieces are merged, one merge each, and every local check is green
- 2026-12-28T13:50Z Every check that runs on the Mac is green on the local head e81b5c668: source checks 36 passed, 0 failed, harness 72 passed. The sources of the new desktop version are fetched for all eight elements that take them, without a new digest.
- 2026-12-28T15:30Z The branch's first run is green in every row. It lands together with the nineteenth, whose image is being built now.
- 2026-12-28T17:10Z Its pieces are in the nineteenth and twentieth joint branches, whose whole runs are going; the one that is green lands tonight.
- 2026-12-28T18:50Z In tonight's landing. Its full run is in its tests since 18:37Z; it goes to main once the red rows, all of them faults of tests, are green with their repairs on the same image.
- 2026-12-28T19:13Z checked: The accepted pieces are merged, one merge each, and every local check is green
- 2026-12-28T19:13Z checked: The desktop's pin is moved, with what the base has to do for it
- 2026-12-28T19:13Z checked: The coordinator has a list of each piece with its commit, its tests and what is noticed
- 2026-12-28T19:13Z checked: A full run on the branch's head is green, and the branch is on main
- 2026-12-28T19:13Z done

## Result

On main (run 52346729081): T2297, T751, T1940's socket, T1813's fourth stage, T2252, and the desktop's fifty-eighth version.
