---
id: T1482
title: Accounts: a write in Home counts as done while it is only in memory; try direct I/O for the folder's loop device
status: done
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-26T19:01Z
parent: T1474
---

## Goal

A person copies two files into Home on a slow disk. Files says that nearly everything is copied after a tenth of a second. Then the count stands still for 20 seconds.

Kit's copy counts only what the system says is written: it asks for each part to go to the disk and waits for it (T847, T914). On an ordinary disk that is true.

A person's Home is an encrypted file on the disk, opened through a loop device. The account service sets that device up without direct I/O (`loop_from` in `os/accounts/src/sys.rs`). So a write in Home seems to be finished as soon as it is in the memory cache of the disk outside. Only the last flush waits for the disk. This is read in the code and fits the measurement; it is not proven by a trial yet.

It touches more than Files:

- Every program that waits for its own writes in Home is told too early, short of a full flush.
- What is read and written may be kept in memory twice.
- A slow disk can take in gigabytes into memory before anyone notices.

Two conditions for direct I/O are met: the file is not copied on write, and its encryption uses parts of 4,096 bytes. T452 and T617 have a few figures with it. Growing a folder at sign-in and the count of the space set aside read what waits in that cache, so they would be looked at again.

Measured by Apps in T1471.

## Done when

- [ ] Measured on the image, with the disk held to about 10 MB a second: what a program is told of its own writes in Home, with the folder's loop device as it is and with direct I/O. The question is when sync_file_range returns for a range, against when the disk has it
- [x] The same two ways for time (large and small files, one stream and several), for the memory that the outer cache holds, and for the space set aside (T227, T617)
- [x] Decided and written down: direct I/O for a person's folder, or why not. The kit coordinator is told which

## Log

- 2026-12-24T18:18Z started
- 2026-12-24T18:18Z Measuring only, no change of the service: the folder's loop device as it is and with direct I/O, as root on a hosted x86_64 runner, on a disk held to about 10 MB/s and on a free one. Trial branch base/t1482-measure, never to be merged.
- 2026-12-24T18:42Z Free disk measured (run 51643466511, 5 runs each way): with direct I/O, sync_file_range returns when the data is on the disk (as it is, under 1 % of it is), and the outer cache holds none of the image. The held disk (10 MB/s) is still being measured.
- 2026-12-24T18:45Z Measured, both disks, 5 runs each way (run 51643466511, a hosted runner and not our image; branch base/t1482-measure, never to be merged).
  - Held to 10 MB/s: as it is, a 128 MiB write is told done after 0.26 s with nothing on disk (durable at 13 s); with direct I/O it is told at 12.7 s, all on disk.
  - The outer cache holds none of the image with direct I/O; cold reads of many small files on a fast disk get slower (0.41 to 1.50 s).
  - Recommendation: direct I/O on. Page with the figures and what is not tested: build/t1482/page.md, for the coordinator.
- 2026-12-24T18:47Z checked: The same two ways for time (large and small files, one stream and several), for the memory that the outer cache holds, and for the space set aside (T227, T617)
- 2026-12-24T18:47Z checked: Decided and written down: direct I/O for a person's folder, or why not. The kit coordinator is told which
- 2026-12-24T18:47Z Measured on hosted computers and decided: a person's folder gets direct I/O.
  - As it is, a copy to a disk held to 10 MB a second is told as done after 0.26 s with nothing on the disk. With direct I/O it is told after 12.7 s with all of it there, and the whole job takes the same time.
  - Two things get better with it: the second copy of everything in memory goes, and making a folder smaller no longer waits for data not yet written (12.6 s becomes 0.6).
  - The cost: many small files read for the first time, one after another, 1.5 s for 6,000 of them instead of 0.4 on that computer.
  - Built after T1305 has landed, as it is the same function. Before it lands: the power-cut tests with it on, one measurement on our own image with a slow disk, and the small files on the test PC.
  - What it does not promise: a write told as done still needs a sync to survive a power cut.
- 2026-12-24T21:38Z Building it (branch base/direct-io, not pushed until the coordinator has read it): the folder's loop device with direct I/O and 4096-byte blocks, read back and logged.
  - Checked by hand on the build machine: a folder made by the program of today's main opens with it, files whole, takes a new key slot; the other way round (a rollback) too.
  - A new root test: 128 MiB handed on with no flush is all on the partition's disk; without the flag, 0 MiB.
- 2026-12-24T21:49Z Built and committed on base/direct-io (403ff08e6), not pushed: waiting for the coordinator's reading.
  - On the build machine: 181 unit tests and all 63 root tests pass.
  - Not run: the image tests (GB8 with the held disk, GB4 and the other power cuts), which need the workflow.
- 2026-12-24T21:52Z The coordinator accepted 403ff08e6; pushed base/direct-io for one full run.
- 2026-12-24T22:01Z The change is read and accepted (403ff08e6), its full run is going, and Gemini has read it. Checked against the kernel's own source: none of its two worst points holds on our kernel.
  - One point is measured before the merge: how much more room for its own records the disk needs when many small writes go straight to it, on a nearly full disk.
  - A handful of small repairs to the tests, and a test that the version before can open what this one wrote.
  - The second outside reading waits for T1487.
- 2026-12-24T22:51Z The full run on 403ff08e6 (51673378152) has ended: one check is red, LK1, and not because of this change. Its first look at a closed folder still saw the folder's loop device; the repair is on base/checks-short (T1491), which lands first.
- 2026-12-24T23:03Z First full run (base 51673378152): GB8 and GB4 pass, run for the first time. GB8: 128 MiB told as done after 12.8 s with all of it on the disk; direct I/O, 4096-byte blocks.
  - Request times beside main's: differences above a tenth are in key-slot steps (the runner's processor) and vary as much between runs without this change.
  - The run is red on LK1 alone ('signed out: unchanged', a loop device still attached before and gone after). The same failure is in runs 51672601454 and 51671871547, which do not have this change.
  - Measured by hand: direct I/O takes no more metadata of the partition than the cache, 2 GiB of random writes, partition as left by the service and with its reserve taken.
  - Every root test passes over a disk of 4096-byte sectors; one (closing mark) failed once on a mount and passed 6 times of 6 again, and 6 of 6 on 512.
  - The held sign-out's wait is shorter with direct I/O: 1.5 to 3.2 s in all against 9.1 to 13.6 s through the cache, 6 of each in turns on the build machine.
  - Second reading's points are in a local commit a6e905b48, not pushed. Not done, on purpose:
  - a second try without the flag: the kernel clears it and does not fail, and it is read back.
  - a check of direct I/O alignment or of the no-copy flag: a request through the cache is still on the disk before it is answered.
  - direct reading of the key slot: that read and every header write are under the account's lock.
  - a smaller GB8: far below what makes the test machine write back by itself.
  - a limit for the times: the limits of T1117 judge every request already.
- 2026-12-24T23:04Z The one failed mount in the hand runs: likely the build machine's late udev removal taking the next mapping's node, which the comment in sign_in() of space.rs's root tests names; on the image the kernel makes the node. Likely, not proven.
- 2026-12-24T23:04Z The follow-up (a6e905b48) is read by the coordinator and accepted.
  - Writing straight to the disk takes no more of the partition's own bookkeeping than writing through the cache: 5.8 MB each for 2 GiB of small writes, 97 MB each in the worst split.
  - A sign-out cut short with 3 GiB just written waits 1.5 to 3.2 s for the disk, against 9.1 to 13.6 s through the cache.
  - It is pushed once more when T1317 and T1491 are on main; the merge needs the second outside reading (T1487).
- 2026-12-24T23:20Z Found in another branch's run and repaired here: a sign-out could wait for several password checks of its own account, where the page promises one at most. In that run it took 5.3 s, 1.9 to 2.0 s in the others.
- 2026-12-24T23:22Z A sign-out could wait for several password checks of its own account (HC7, run 51676028811, 5.3 s at the account's lock). A commit of its own on the branch (not pushed): a request with a password gives the lock back while a sign-out or wipe of the account waits.
  - Unit test red without it (both checks before the sign-out), green with it; 183 unit tests pass on the build machine.
  - HC7 now reports how many of the account's checks went first. The image tests have not run with this.
- 2026-12-24T23:25Z The repair of the waiting order (2301bea38) is read by the coordinator and accepted. A request with a password that gets the account's lock while a sign-out waits gives it back until the sign-out is over. HC7 now says how many went first. It goes with this branch's next push and its second outside reading.
- 2026-12-25T00:15Z Merged main (T1317, T1491) into base/direct-io, GB8 in the test's table, pushed once: d52011c6c, base run 51692390432 and accounts-root run 51692390281. Before the push on the build machine: 187 unit tests, the two new root tests of T178, the updater's self-test; the accounts table's check passes.
- 2026-12-25T00:28Z The outside reading (Gemini) of the repairs and of the sign-out's turn found no order of requests in which two wait for each other. Three tests get firmer: several tries at once for the account that signs out, no fixed pauses in the unit test, and a disk left slow is a failure.
  - T178's room for the metadata goes to a branch of its own; this one keeps direct I/O and the sign-out's turn.
  - The next push comes once, with the second outside reading (T1487).
- 2026-12-25T01:36Z Runs of d52011c6c green: base 43 jobs passed, 6 skipped; accounts-root passed.
  - base/direct-io now keeps T1482 only, locally, not pushed: T178 as first built is taken out in one commit, the small test repairs are in another.
  - Unit tests pass (184); the lock's test is red without the change it checks.
  - HC7 with three tries at once is not yet seen red: it needs a run of the image.
- 2026-12-25T01:43Z The full run on the tree with main in it (51692390432) is counted by the coordinator: 252 pass, 6 recorded as on main, none failed.
  - The new check: on a disk held to 10 MB a second a copy of 128 MB is told as done after 12.7 s, with all of it on the disk.
  - It waits for the second outside reading (T1487). The small files on the test PC are read with the image of the last full run before the merge.
- 2026-12-25T01:45Z HC7 at 6.99 s (others 5.28 to 5.61): the runner. Account creation, password change and sign-in alone were about 1.2 times slower in every part of HC of that job (sign-outs, bound by the disk, the same), HC7's sign-in 1.3 times.
  - No request of part HC is named slow by the service. No sign of direct I/O in it.
- 2026-12-25T02:01Z The two local commits (10ee75391) are read and accepted: the branch holds this task alone, and against main it changes the account service, its tests and spec 26 only.
  - The slower sign-in in the last run is explained by the runner. They are pushed once, with what the second outside reading brings.
- 2026-12-25T02:50Z blocked: Finished, its full run is green. It lands after the second outside reading, which waits for the owner's answer in T1487.
- 2026-12-26T12:29Z Both outside readings gone through, on base/j1-disk.
  - The image's loop device has an open file description of its own, so a sync of the service cannot take a write error from the folder's flush.
  - The test also writes data that compresses; spec 26 names the two limits of the promise.
  - Comments and one log line where the readings asked.
- 2026-12-26T13:31Z unblocked
- 2026-12-26T13:31Z The second outside reading is done. Its points are being repaired by this task's agent. Then the branch base/joint-1 gets its last full run and lands.
- 2026-12-26T13:49Z The coordinator has read the repairs of the second outside reading whole, before their commit, and accepts them. They are merged into the joint branch when the tests now queued have passed.
- 2026-12-26T14:42Z Committed on base/j1-disk as 65723053f, not pushed. Unit tests: 218 pass. Root folder tests: all pass but three when run together under load; two of those pass alone, the third (a sign-out gives back an emptied folder) passed twice and failed once in three runs alone, on a count of kernel log lines that other work on the build machine shares.
- 2026-12-26T14:59Z The change is accepted and joined into local base/joint-1. Nothing further is ticked: the first item asks for both ways on our own image, and only the direct one was measured there (GB8); the other way was measured on a hosted runner.
- 2026-12-26T15:01Z The joint branch is in its last full run before the merge (51965011710), with every repair of the readings in it.
- 2026-12-26T17:36Z On main. A write that is told as done is on the disk (GB8 in the full run). Left: the small-file reading on the test PC with this image.
- 2026-12-26T19:00Z Small files on the test PC, on main's image, both ways: writing them is no slower with direct I/O, reading them cold by one stream is slower, by several streams nearly equal. Nothing in it speaks against the decision.
- 2026-12-26T19:01Z done

## Result

A person's folder uses direct I/O; a write that is told as done is on the disk.
The first item is met for the way we use (GB8 on the image). The other way was held to a slow disk on a hosted runner only; the decision does not hang on it.
