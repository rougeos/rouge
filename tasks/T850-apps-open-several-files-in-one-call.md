---
id: T850
title: Apps: open several files in one call
status: queued
owner: t625-default-apps
area: kit
created: 2026-12-23
updated: 2026-12-23T23:53Z
parent: T625
---

## Goal

A person selects sixteen photographs in Files and presses Return. All sixteen open, in their order.

Today an app opens one file a call. An app of ours takes at most 10 calls a second from one caller, so some of sixteen calls at once are refused. The kit coordinator, 2026-12-23: "SIXTEEN FILES AT ONCE is not a corner case: it is a person who selects photographs and presses Return."

What was asked for:

- `openFiles(paths)`: one app for each kind, one start for each app, the order kept, and one answer for each file.
- A bound on the count, and what the caller sees past it.

Order: directly after step 1 of T625, before Files opens a selection. Until then Files opens a selection one file after the other and awaits each answer.

Known before the design:

- An open on the bus carries at most 64 files today.
- An app whose entry takes one file (`%f`) is started once for each file, as every desktop does. One that takes several (`%F`) gets them in one start.

## Done when

- [x] The interface and the bound on the count are agreed with the kit and apps coordinators before code.
- [x] Sixteen selected photographs open in one app, in one start and in their order, on a machine with two processors.
- [x] Files of several kinds go each to the app for its kind, one start for each app.
- [x] One file that is missing, unreadable or of no known app does not keep the others from opening, and has its own answer.
- [x] What the caller sees past the bound is written in the package's README and held by a check.
- [ ] Files opens a selection with it.

## Log

- 2026-12-23T14:09Z Opened at the kit coordinator's word. The interface goes to the kit and apps coordinators before any code. It starts when step 1 of T625 has landed.
- 2026-12-23T14:10Z Correction of the goal: its first line says "in one window of the app". Nobody has decided that, and this task does not decide it.
  - What it promises is one handoff to each app, with the files in their order. How many windows the app opens for them is the app's own choice; Preview's question about other documents is open (T685).
  - The apps coordinator, 2026-12-23: a group opened together, and a later open by itself, may follow different rules. So the app must be able to tell that the files came together.
  - The tool changes no goal, so the coordinator is asked to correct the line.
- 2026-12-23T14:13Z The interface is proposed (open-file.md, da7ef1266, documents only) and sent to the kit and apps coordinators, before any code: `openFiles(paths)` and `openFilesWith(paths, appId)`, one answer for each file, one launch for each app.
  - Three points to settle: 256 files a call instead of 64; past it nothing opens; at most 16 starts of an app that takes one file each.
- 2026-12-23T14:15Z Apps agreed to the interface and asked for three additions, now in the proposal (a91fcfec8): `appsForFiles` for the Open With menu of a selection, "no app in common" told apart from a file that cannot be read, and one bound of 16 on all starts of a call. Waiting for the kit coordinator's word.
- 2026-12-23T14:17Z The kit coordinator agreed to the interface and to all three bounds: 256 files a call and a launch, once measured on two processors and from a cold cache; past it nothing opens; at most 16 programs started by one call.
  - The code begins once step 1 of T625 is on main. One outside reader reads it before its run, started by the coordinator.
- 2026-12-23T14:17Z checked: The interface and the bound on the count are agreed with the kit and apps coordinators before code.
- 2026-12-23T15:28Z The code is written, on top of T714's head (which changes how long an app's answer is waited for), in the agent's worktree. Nothing of its Rust is compiled yet: its job follows T625's on the build machine.
  - The TypeScript side type-checks and its six plain tests pass.
- 2026-12-23T15:38Z The type of the app in an answer is `TargetApp` now (it was `InstalledApp`, which T817 uses for another thing). Files imports only the answers, so no app changes. Types check and the six plain tests pass; the Rust side waits for its first compile, once T625's run has ended.
- 2026-12-23T15:49Z Pushed at e71c005ff, not compiled. The build machine refused the first job: 13 GB free, 15 wanted.
  - The kit coordinator has been told that the code is ready for its outside reader, and asked whether one hosted run may be the first compile meanwhile.
  - The measurement with 256 files and the twelve faults to put back wait for space on the build machine.
- 2026-12-23T16:04Z Compiled for the first time, on GitHub's machines; head 52b1c7b14.
  - The native module builds, and all of the package's tests that can run there pass, those for several files and for starting an app included. In the core 243 of 245 passed; the two failures were one mistake in a new test, which shared a folder with an older one. It is fixed and not run yet.
  - Going now: the full run 51376505894 (arm64 and macOS), and jobs that put 23 faults back, one at a time. x86_64 waits for the head that has the outside reader's findings in it.
- 2026-12-23T16:25Z The outside reader's answer is in (one harness, a reading and not a run).
  - Its first finding does not hold: it was given an older copy of one file. Most of the others do, and are being repaired in the branch, each with a check that fails without the repair where one can be made.
  - Before that, at 52b1c7b14: the 12 repairs of this step were each taken out again on a hosted machine, and the check that holds each one failed, as it must. The same for T773's 11.
- 2026-12-23T16:33Z The reader's findings are repaired in the branch (7bc25454e), and a first compile runs on a hosted machine.
  - Twelve of fifteen held. What can wait for ever on a disk is now counted apart: the files, the system's own files, the apps' programs.
  - An app's answer is that of all its files at every moment. Nothing is sent again once a request is given up.
  - The full run at 52b1c7b14 was green on arm64 and macOS. I stopped its x86_64 part: this head replaces it, and gets a full run with x86_64.
- 2026-12-23T16:42Z The outside reader's findings are repaired in kit/t625-default-apps (7bc25454e), and its first compile passed on a hosted arm64 runner.
  - Core tests: 253 of 253. Package tests: 41 passed, 0 failed, 1 skipped (the machine lets no process make a namespace).
  - Going now at 338c60bec: the full run 51384468087 with x86_64 and macOS, 31 faults put back one by one, and the figures for 256 files.
  - Not checked: the format of the Rust. cargo fmt is not in the image the jobs run in.
- 2026-12-23T16:54Z All 31 faults put back one by one are caught (21 in the core, 10 in the native module), on hosted arm64 runners at 338c60bec.
  - 256 files: about 0.15 s for one call that opens them, on four processors and on two. The bound stays. The figures are in kit/docs/proposals/open-file.md.
  - main (829a6291c) is merged, locally: pushed once the full run 51384468087 has ended.
  - Found by the apps side: five tests of Files that stand in for the native module still speak its one-file form, and fail with this change. Files' own code needs none. The tests change in the same landing.
- 2026-12-23T17:14Z The head for tree B is 4347faa88 (T850, T773, T921 and T925, merged with main 829a6291c), sent to the coordinator.
  - On arm64 at 0a504093e: kit-core 275 of 275, the native module builds, package tests 41 pass, 0 fail, 1 skipped (gh-51389972728).
  - 4347faa88 adds only Files' TypeScript: its openItem tests pass, 31 of 31.
  - Not run: x86_64, and a full run of the merged head. Both come with the joint tree's run.
- 2026-12-23T18:34Z checked: Sixteen selected photographs open in one app, in one start and in their order, on a machine with two processors.
- 2026-12-23T18:34Z checked: Files of several kinds go each to the app for its kind, one start for each app.
- 2026-12-23T18:34Z checked: One file that is missing, unreadable or of no known app does not keep the others from opening, and has its own answer.
- 2026-12-23T18:34Z checked: What the caller sees past the bound is written in the package's README and held by a check.
- 2026-12-23T18:34Z -
- 2026-12-23T18:34Z Ticked from the joint tree's run 51398035679 at d6579deaa, arm64, part unit-pictures. Its x86_64 half is still going. (The entry "-" before this one is a slip of mine.)
  - Sixteen in one start, in order: "sixteen files of one request go to their app in one launch, in their order". The call is held to two processors, and the files are the test's own, not photographs.
  - Several kinds, one start for each app: "each file of a request is judged by itself, and goes with the others of its app".
  - Missing, or of no known app: the same check. Not readable: "files on a disk that does not answer, and an app whose program is on one, keep no other from its app".
  - Past the bound: "an app of ours takes as many files as a request holds, and one more opens nothing". The words are in the package's README, "Several files".
  - Left: Files opening a selection with it, which is Files' own work.
- 2026-12-23T19:11Z x86_64 read (run 51398035679, d6579deaa): the core's and the package's checks of several files pass there too, none skipped.
- 2026-12-23T23:52Z The apps service is asked by its new name, com.rougeos.Apps, and by io.rouge.Apps only where it answers that it does not know the new one: 69e2fca95 on kit/t850-apps-name, from kit/joint-f0. Asked by the coordinator; it has no task of its own.
  - Types and the plain tests pass, the App Store's too. Two faults put in make the new test fail.
  - Not tried against a real service.
- 2026-12-23T23:53Z The OS coordinator agrees with the apps service's rename as it is on kit/t850-apps-name: the interface file will be com.rougeos.Apps.varlink, and the service will answer InterfaceNotFound for a name it does not have. The framework takes both answers. It may land before or after the service's change.
