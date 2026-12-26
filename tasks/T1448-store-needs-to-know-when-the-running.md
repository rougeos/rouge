---
id: T1448
title: Store needs to know when the running build changes
status: done
owner: t1448-open-builds
area: os
created: 2026-12-24
updated: 2026-12-26T17:36Z
parent: T1445
---

## Goal

In T1443 an installed update left version one open on version two. After normal exit a fresh List cleared Restart within 63 ms in two arm64 trials. Watch correctly kept the completed job’s original result. A Store page left open gets no new inventory reading. An exit reported before the list changes can also leave the page out of date.

## Done when

- [x] Provide or identify an account-scoped change indication for current running builds once a new List can see the change. Preserve completed job history. Include the same number of processes after a replacement, where the commit changed.
- [x] Show the smallest supported consumer example for Kit and Store. Check a normal exit, immediate relaunch and interrupted reading without assuming a failed request means the app stopped.

## Log

- 2026-12-25T06:53Z assigned: t1448-open-builds
- 2026-12-25T06:54Z Reading done: how List finds open builds and how Watch works. Writing the one-page design.
- 2026-12-25T06:55Z One-page design written and sent to the coordinator. Nothing built yet; waiting for the answer.
- 2026-12-25T06:56Z The design is read and accepted: List and Watch both carry a short mark that stands for the builds open now. When the two differ, the page asks for the list again, so a page left open corrects itself within about a second.
  - The desktop and Apps are told of the two new fields before anything lands. Building starts.
- 2026-12-25T06:58Z Committed: a start of an app that wrote no pid no longer counts as open (test red without the fix). Building the mark next.
- 2026-12-25T07:06Z Committed on the branch: List and Watch carry open_mark. 87 unit tests and clippy pass, one image check added, not yet run. Kit's test of the interface file fails until Kit reads the two new fields. Measuring cost.
- 2026-12-25T07:10Z Measured on the build machine: one reading 2 us with nothing open, 110 us with 10. Service private memory 3.25 MB, about 3.3 to 3.4 MB with a watcher.
- 2026-12-25T07:13Z The service's half is built and read whole by the OS coordinator: accepted. List and Watch carry a mark of the builds that are open; a held Watch says another one within about a second.
  - One reading a second for all watchers together, and none while nobody watches: about 0.1 ms with ten apps open.
  - Its first run comes next. The framework's reader has to land in the same merge (its test holds the reader to the interface file); the desktop's coordinator is asked who makes it.
- 2026-12-25T07:19Z Kit's reader of the mark committed on the branch (not pushed). Kit's package tests, the Store's and Settings' pass, type check clean. Image check run 51745580959 in progress.
- 2026-12-25T07:19Z The framework's reader is written and read (Kit agreed to it and reads the commit too). The image test of it is running; then the framework's own checks, once.
  - It is an eighth piece for the shared branch: it lands with the others after the second outside reading (T1487).
- 2026-12-25T08:00Z The image run 51745580959 is green: 142 pass, 2 recorded, counted by the OS coordinator. The framework's reader is pushed, its Kit run is under way.
- 2026-12-25T08:13Z The first of the two outside readings (Gemini) is done and checked against the code: nothing to repair in the service; four tests are made stricter.
- 2026-12-25T08:17Z Both runs passed. Image run: 68 of 68 app service checks held. Kit run: unit job green, Files 655 passed and none failed, Store 132, Settings 60. Waiting for the second outside reading; not landed.
- 2026-12-25T08:18Z Four test gaps from the outside reading closed and committed, not pushed. Two shown to fail on broken code. Unit tests, clippy and Kit's test file pass; the image case has not run with the change.
- 2026-12-25T08:19Z The four stricter tests are made and read by the OS coordinator (local, on the branch). The image's test now also asks that an app's end is told within 3.5 s; that figure is measured with the joint branch's next run.
- 2026-12-25T09:35Z blocked: Finished and tested on the shared branch. It lands after the second outside reading, which waits for the owner's answer in T1487.
- 2026-12-26T12:39Z Review points repaired in code and text; 92 unit tests, clippy and the service check pass. Waiting about 25 minutes in the shared build lock, behind other builds, for the last measurement of what one look costs.
- 2026-12-26T12:53Z Review points repaired, both readings, in one local commit on the work branch base/j1-apps: 92 unit tests, 21 Kit service tests, clippy and the service check pass. Not run: the image test and the Kit and desktop workflows.
- 2026-12-26T12:58Z The repairs after both readings are read and accepted, and merged into base/joint-1 (local). The service reads Flatpak's notes of each start itself, with limits, and what it cannot tell it says as not known. Kit has the changed words.
  - What is left: the full run of base/joint-1, and the landing.
- 2026-12-26T15:01Z The joint branch is in its last full run before the merge (51965011710), with every repair of the readings in it.
- 2026-12-26T15:28Z OS coordinator: the joint branch's images did not build. One check in the start-up pieces' element used a program that the build's sandbox does not have, and two tests of the apps service needed a session folder there. Both are repaired and pushed (c83cb85af); the full run has started again.
- 2026-12-26T17:36Z checked: Provide or identify an account-scoped change indication for current running builds once a new List can see the change. Preserve completed job history. Include the same number of processes after a replacement, where the commit changed.
- 2026-12-26T17:36Z checked: Show the smallest supported consumer example for Kit and Store. Check a normal exit, immediate relaunch and interrupted reading without assuming a failed request means the app stopped.
- 2026-12-26T17:36Z unblocked
- 2026-12-26T17:36Z done

## Result

On main. The apps service says for each app which build is running, and gives a new mark when that changes. The Store takes it with its next desktop build (T1652).
