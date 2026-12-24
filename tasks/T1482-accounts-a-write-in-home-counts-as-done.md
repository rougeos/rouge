---
id: T1482
title: Accounts: a write in Home counts as done while it is only in memory; try direct I/O for the folder's loop device
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T18:18Z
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
- [ ] The same two ways for time (large and small files, one stream and several), for the memory that the outer cache holds, and for the space set aside (T227, T617)
- [ ] Decided and written down: direct I/O for a person's folder, or why not. The kit coordinator is told which

## Log

- 2026-12-24T18:18Z started
- 2026-12-24T18:18Z Measuring only, no change of the service: the folder's loop device as it is and with direct I/O, as root on a hosted x86_64 runner, on a disk held to about 10 MB/s and on a free one. Trial branch base/t1482-measure, never to be merged.
