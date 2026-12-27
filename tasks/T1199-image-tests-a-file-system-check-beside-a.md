---
id: T1199
title: Image tests: a file system check beside a commit is not read as damage
status: done
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T04:54Z
parent: T262
---

## Goal

The test that cuts the power while room is taken back for an update (R3) failed once, on 2026-12-24, with nothing wrong in the data: the file read back identical, the error counters were zero, and the update was staged afterwards.

The file system's own check (scrub) had reported something, and the test kept only its last two lines. The kernel's code shows a harmless case that looks like this: the check starts while a commit is finishing, and reads a superblock that is one commit newer than it expects.

The test tells that case from a real fault, and keeps all that was said.

## Done when

- [x] The harmless case passes only with the kernel's line that proves it, and a second check that is clean
- [x] Any other finding still fails, with the whole evidence
- [x] R3 is green in a run on main

## Log

- 2026-12-24T03:13Z Seen in run 51489536684 (a branch that does not touch this code), job updates MS: R3's scrub had something to report with 0 uncorrectable, the device counters were zero, the 1 GiB file read back identical, and the update was staged.
  - From the kernel's code (7.4, fs/btrfs): a commit writes the superblocks, then frees space, and only then notes its own number as the last committed. A scrub that starts between the two counts an error. This is the likely cause and not proven: the test had thrown the detail away.
  - The test now keeps all that is said. It accepts superblocks exactly one commit newer than expected, by the kernel's own line, followed by a second scrub that is clean. Everything else fails. Five unit tests.
  - It goes to main with the next landing.
- 2026-12-24T03:15Z Corrected: T527's agent made the other harmless case by hand: a power cut between the writes of the superblock's two copies leaves one of them a commit behind until the next commit. The test now accepts one commit of difference in either direction, and only when a second scrub, after a commit, is clean. Two commits or more, a wrong checksum, or anything else fails.
  - Which of the two it was in the failed run is not known.
- 2026-12-24T03:24Z OS coordinator: on main (349b9c37b). It is judged by main's next full run.
- 2026-12-24T03:34Z OS coordinator: the same test passed on the second attempt of run 51489536684, with nothing changed, as a harmless race would. What scrub had found was not kept in the first attempt; from now on it is.
- 2026-12-24T04:54Z checked: The harmless case passes only with the kernel's line that proves it, and a second check that is clean
- 2026-12-24T04:54Z checked: Any other finding still fails, with the whole evidence
- 2026-12-24T04:54Z checked: R3 is green in a run on main
- 2026-12-24T04:54Z R3 is green in main's full run 51500090889: the update stages after the power cut, the folder's file is whole and the scrub finds nothing. Closed.
  - If scrub ever finds the harmless case again, its whole report is now in the evidence.
- 2026-12-24T04:54Z done
