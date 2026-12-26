---
id: T1521
title: Accounts: the five pieces that wait for the outside reading land together
status: done
owner: t1521-joint
area: os
created: 2026-12-25
updated: 2026-12-26T17:35Z
parent: T1487
---

## Goal

Five finished pieces wait for one answer (T1487): the storage overview (T803), writes that count when they are on the disk (T1482), the memory guard (T1308), the sign-in screen's first part (T1306) and a Mac's boot pieces (T261).

One after the other, each would need its own merge and its own full run of about an hour. Together they need one.

So they are merged into one branch ahead of time, on this side only. Nothing is pushed before the outside readings are done and what they bring is in.

## Done when

- [x] One local branch holds main and the five, each conflict resolved with both sides' purpose kept
- [x] The checks that run without a full image pass on it, and what each piece promised is still there
- [x] After the readings: one push, one full run, one landing

## Log

- 2026-12-25T03:33Z started
- 2026-12-25T03:33Z Branch base/joint-1 made from main. The first piece (space) merged, no conflicts.
- 2026-12-25T03:34Z Direct writes and the memory guard merged; two conflicts in the first, both kept both sides. Next: the sign-in screen's part and the boot pieces.
- 2026-12-25T03:43Z The sign-in screen's part merged: two conflicts, plus one fix the merge needs so that its sign-ins also update the space files. Account service and memory guard compile and their tests run.
- 2026-12-25T03:47Z All five are on one local branch, not pushed. The checks without a full image pass; account service, memory guard and peer unit tests pass. Two tests failed once each in a full run and passed on rerun. Waits for the outside readings.
- 2026-12-25T03:47Z checked: One local branch holds main and the five, each conflict resolved with both sides' purpose kept
- 2026-12-25T03:47Z checked: The checks that run without a full image pass on it, and what each piece promised is still there
- 2026-12-25T03:48Z The joint branch is read by the coordinator, every resolved conflict and the points where the pieces meet: accepted (4c0125f34, on this side only).
  - Before its one push: a check that the storage overview is written after a sign-in from the sign-in screen too. No test covers that yet.
- 2026-12-25T03:48Z blocked: Ready. It waits for the outside readings, and they wait for the owner's answer in T1487.
- 2026-12-25T03:49Z A check added for the sign-in screen's space file (G20's guest part). Not run: it needs an image.
- 2026-12-25T05:05Z A sixth piece joins: the room for the disk's own bookkeeping (T178). The merged branch is pushed, run 51729031165: the first full run of all six together, so that what they do to each other is found before the last readings, not after.
- 2026-12-25T05:28Z The desktop asked for one word more on the password check's connection: the service now says "ready" once a password can really be asked, on the lock screen's socket and on the sign-in screen's. Read and accepted, on the joint branch; its first test on a running system is the branch's next full run.
- 2026-12-25T05:57Z First full run of the six pieces together: 251 pass, 6 recorded, 3 fail, from two causes.
  - The room for the file system's metadata is made at the first start of a fresh test disk, and that start is then too slow (54 s, limit 30). The program that makes test disks will do it, as the installer does already. The limit stays.
  - The memory guard paused a load that should have been let through. Pausing is off in what we ship; the cause is being looked for before the rule or the test is changed.
  - Everything else passes, the sign-in screen, the space answer and the boot pieces included.
- 2026-12-25T06:03Z The run has ended: 265 pass, 6 recorded, 3 fail, the same three as before. The updates, the power cuts, the product's image and the starts with a hanging disk check pass with all six pieces in.
- 2026-12-25T06:16Z The second round of the room for a full disk (T178) is merged, on this side only: all local checks pass. The memory guard's changes come next; then one push and one full run.
- 2026-12-25T06:31Z Pushed with all six pieces in their newest state, for a run of the two groups that were red or changed (accounts, memory). The full run comes before the landing.
- 2026-12-25T06:52Z The fallback of a bad update (T054) is joined to the six pieces, on this side only: it and the boot files of a Mac (T261) change the same command, and one helper now serves both. All local checks pass. It is pushed after the two runs in progress.
- 2026-12-25T07:14Z The second, short run of the shared branch is green: 167 tests pass, 3 only record something, none failed.
  - The memory guard's test passes with its new loads, and the space test holds after a restart.
  - The two start-time checks that were red in the first run (groups GB and F4) pass: middle 14.3 and 16.3 s, limit 30.
  - Still to come before the merge: T054's repair of its part B, main taken over, the second outside reading (T1487), and one full run.
- 2026-12-25T07:59Z Main, the two update branches and the open-builds branch merged into the shared branch; local checks pass. Not pushed: waits for the coordinator's reading.
- 2026-12-25T08:00Z Nine pieces are on the shared branch now, with main taken over; I read how each conflict was resolved. A limited run (updates and accounts) is started: the first with the fall-back and the version in between in one updater.
- 2026-12-25T08:22Z Two of its branches moved on after the first outside reading: T1489 (ten repairs) and T1448 (four stricter tests). They are merged in once the run that is going has ended. Gemini is reading the last form of three more pieces: T178, T1306 and T1308.
- 2026-12-25T08:33Z The readings of the sign-in screen's last change, the memory guard's last change and the metadata room's program (second time) are in and checked against the code. A few small repairs and stricter tests go to each author; no further reading of these three by the same reader. They come into the joint branch together with the updater's and the Store's repairs, after its run in progress.
- 2026-12-25T08:50Z The run with updates and accounts on the shared branch is green: update tests and account groups pass, none slow. Figures sent to the coordinator.
- 2026-12-25T08:51Z The joint branch's run is green (51751633089, 47 minutes, x86_64: updates and accounts): 199 checks passed, 2 only record something, none failed. Read by the coordinator.
  - A bad version is left by itself: back after 3 panics in 76 s; a version that never gets good is left after 3 restarts at its deadline.
  - An update over a version that may not be skipped takes its two restarts by itself.
  - The repairs from the last readings are merged in now. One more full run follows, on top of main with the sixteenth desktop.
- 2026-12-25T08:55Z The five repairs are merged on the shared branch, with a check added to the two-restart test. Local checks pass. Not pushed: waits for main.
- 2026-12-25T08:55Z The five branches with the last repairs are merged in locally, without a conflict (76e25e89c, not pushed), and every local check passes, the unit tests of five programs among them. ST2 now also checks that the rest of an update is staged only after its start was marked good; it runs with the next push.
  - Next: main with the sixteenth desktop is merged in, then one full run.
- 2026-12-25T14:08Z Main at defba65e6 is merged into base/joint-1, six conflicts, both sides kept. Local checks and the account service's unit tests pass. Not pushed; waiting for the coordinator's reading.
- 2026-12-25T14:09Z Main of today (defba65e6) is merged in: f5f9cc765. Six conflicts, both sides kept in each, read by the OS coordinator. Its full run starts now, to find trouble early; it does not land before the answer in T1487.
  - New for these pieces: the tests' power cut now takes the security chip's power too.
- 2026-12-25T14:23Z Correction: the full run is 51797336034. The number logged before, 51797335967, is the account service's own tests on the same commit; they passed.
- 2026-12-25T15:11Z Full run on f5f9cc765 ended: one red test, G20, where an old check does not fit the newer way of turning the measurement off; nothing changed yet. All power-cut and timing tests passed. Some groups took over 15 minutes.
- 2026-12-25T15:13Z The full run on the merged branch, 51797336034: 283 pass, 6 recorded, 1 fail, read by the OS coordinator.
  - The one that failed is a check of the sign-in screen's test (G20). It looked for the old reason why a measurement is skipped; since T1548 it is skipped for everyone. What the check is about still holds.
  - The check is changed to ask for the outcome, and the sign-in screen's own switch, now without effect, goes.
  - The stricter power cut caused nothing: every power-cut test passed.
  - Next full run: after the desktop's eighteenth build is on main and merged in, so that one run covers both.
- 2026-12-25T15:13Z G20's check now asks for the outcome, and the greeter's own drop-in is gone. Committed on base/joint-1, not pushed.
- 2026-12-25T15:13Z Next: once base/joint-3 is on main, main is merged in, and one full run covers that merge and the G20 fix.
- 2026-12-25T15:55Z Main at c4fd385c8 is merged into base/joint-1 with no conflicts, and T10's message is corrected. Local checks pass. Not pushed.
- 2026-12-25T16:16Z Main (c4fd385c8, with the desktop's eighteenth build) is merged in without a conflict, and the sign-in screen's check asks for the outcome. Read by the OS coordinator and pushed as a33eb7a95. Full run: 51813054083.
- 2026-12-25T17:07Z Full run 51813054083: 282 pass, 6 recorded, 2 fail, read by the OS coordinator.
  - The sign-in screen's test (G20): a slip in the corrected test. A new variable hides a helper of the same name. Everything after it in the test passed.
  - One question about the disk's space took 2.7 s, over its limit of 2. It waited for a folder that was being resized on a full disk. That is as old as main, where it took up to 1.6 s; it is repaired here, and the limit stays.
- 2026-12-25T17:20Z The two red tests of the last run are repaired on base/joint-1, not pushed: G20's check and T1556.
- 2026-12-25T17:20Z Both red tests are repaired (bb3e8a3a9, 41a2a0833), read by the OS coordinator and pushed; the full run on 41a2a0833 is on its way.
- 2026-12-25T17:56Z Full run 51821013201 on 41a2a0833: success, 284 pass, 6 recorded, none failed, in 35 minutes. Read by the OS coordinator. The sign-in screen's test (G20) passes whole.
  - One small change is on the branch since, not pushed: T1556's second step (2585a2145). It goes with the next push, which the landing needs anyway.
  - The branch waits for the second outside reader only (T1487). The reading material is ready.
- 2026-12-25T21:35Z One more small repair on the joint branch, found by a new check of the installer's: the sign-in screen's user had no fixed number, so its file would have moved the numbers of the service users after it. It is 849 now. Goes with the final run.
- 2026-12-26T11:38Z The owner's answer in T1487 lets the readings go on: a fresh reader reads the nine pieces now. Main is merged into the branch, and all local checks pass. Its last full run starts when the readings are in and main's new image is saved.
- 2026-12-26T13:31Z blocked: The second outside reading is done. It lands with base/joint-1, after the last repairs there and a full run.
- 2026-12-26T17:35Z checked: After the readings: one push, one full run, one landing
- 2026-12-26T17:35Z unblocked
- 2026-12-26T17:35Z done

## Result

On main with the first joint branch: 299 results in one full run, and the update tests once more after a correction of one test's own set-up, all green.
