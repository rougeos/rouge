---
id: T1987
title: Apps: an install does not wait for a source that it does not need
status: done
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-29T05:19Z
parent: T516
---

## Goal

An app from a source that answers should install at once, also when another source is silent.

Seen in a test on 2026-12-27: the apps' common runtime was not there yet, so the package tool asked every source that was on for it. One of them did not answer, and the installation stood still for four minutes. Nobody would know why.

First it is tried with the apps service itself, which people's installs go through: one source that answers, one that is silent, and the runtime missing.

## Done when

- [x] Tried through the apps service with one silent source, with the time it takes
- [x] An install whose app and runtime come from sources that answer does not wait for the silent one
- [x] Where a source that is needed is silent, the person is told so within the service's own limit
- [x] A test holds it

## Log

- 2026-12-27T07:17Z assigned: t1138-app-names
- 2026-12-27T07:17Z started
- 2026-12-27T07:44Z Tried through the apps service (unit fixtures, one silent source sorted before the one that has the runtime, nothing cached): Look ends at 28 s with an error, every time, and the first half waits 360 s, past the job's 300 s. With the runtime in the app's own source there is no wait (T1309). Design sent to the coordinator; nothing built yet.
- 2026-12-27T07:44Z checked: Tried through the apps service with one silent source, with the time it takes
- 2026-12-27T07:50Z Waits: the fault needs a second source beside the app's own that is silent and a third that has the runtime; the images have two sources at most, so no computer can be in it yet.
  - Design, numbers and a simpler way to try first are in build/t1987/design.md.
- 2026-12-27T07:50Z blocked: Waits for a third app source (T1600): with two, there is no other source that could be silent before the good one.
- 2026-12-28T19:17Z The third source is on main (Flatport, T1600), so there is now a source that can be silent before the good one. The design is written (build/t1987/design.md); this can be built.
- 2026-12-28T19:17Z unblocked
- 2026-12-28T19:25Z started
- 2026-12-28T19:55Z Built on branch base/silent-source (local, not pushed): the next source is asked after 5 s, a late one still counts. New unit test red without the change; 166 service tests pass, 1 ignored. New F14 check written, not yet run on an image. Waits for the coordinator to read the diff.
- 2026-12-28T19:55Z checked: An install whose app and runtime come from sources that answer does not wait for the silent one
- 2026-12-28T19:55Z checked: Where a source that is needed is silent, the person is told so within the service's own limit
- 2026-12-28T19:55Z checked: A test holds it
- 2026-12-28T20:04Z Diff read and approved. The first half now ends at once after its last word. 50 processes of the new test: all exit 0. 166 tests pass, 1 ignored. Clippy has 5 findings in lines this work does not touch.
- 2026-12-28T20:13Z Pushed base/silent-source (e507b00f7f), base run 52376500371 with the image and accounts jobs. F14's rows are still to be read.
- 2026-12-28T21:06Z Run 52376500371: all 85 F14 checks held; F14 is red only for its count (83). The new check also proved nothing: the later source was known to have the runtime and was asked first. Both repaired in the test, local commit; to be read, then F14 by hand.
- 2026-12-28T21:07Z Test repair read and pushed (8dcbc15ab3). F14 started by hand: accounts run 52385757777, part FP, on run 52376500371's image. Its result is still to be read.
- 2026-12-28T22:36Z Finished, and green on an image. It lands with the twenty-third joint branch, and is closed then. Nobody works on it until then.
- 2026-12-29T00:16Z Finished, and in the twenty-third joint branch, whose first full run is under way (52406749707). Nobody works on it until that is read.
- 2026-12-29T01:58Z Its rows were green in the twenty-third's first full run (52406749707). The second one is under way (52427324947); the task is closed when that branch is on main.
- 2026-12-29T02:01Z F14's 'no network is Offline' was red once on main (52413087791): the question was cut after 28 s with SourceDown, so a default route was there again at its end; a green run answers Offline in 3 s. Test repair on the local branch base/f14-offline: the network's device is disconnected for that question, and the routes are recorded at its end. Not run.
- 2026-12-29T02:30Z The repaired check of an app store without a network is green on main's image (part FP, run 52430313846): the service answers 'offline' after 3 s, with the network really gone until the answer is there. All 31 rows of that part are as they should be. It goes into the twenty-fourth joint branch.
- 2026-12-29T05:03Z assigned: os-coordinator
- 2026-12-29T05:03Z The work is done and in the twenty-third joint branch, whose full run is 52448023589. The coordinator reads it and lands it.
- 2026-12-29T05:19Z On main with the twenty-third joint branch (145881156f), after its full run 52448023589: every row passed. main's own full run is 52455504048.
- 2026-12-29T05:19Z done
