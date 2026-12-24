---
id: T1482
title: Accounts: a write in Home counts as done while it is only in memory; try direct I/O for the folder's loop device
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T22:01Z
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
