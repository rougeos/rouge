---
id: T1236
title: Files — Resume a folder walk after the destination fills up
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:03Z
parent: T797
---

## Goal

In T1219 the third file copied on Retry but a fourth was never visited. T1225 could only simulate those last bytes. Join the actual folder walk, directory operations, queue and progress in a private Linux trial.

Use a generated tree with an empty folder, a nested file, and a name that cannot be represented as text. Keep publication, Stop and crash recovery choices open. Keep the normal Files commands disabled for folders.

## Done when

- [x] Run the walk through a full destination and one explicit Retry. Check every resulting name and byte, including the next file after the retry. Compare a clean run and a changed destination. Keep earlier work intact and never retry automatically.
- [x] Check real completion and failure against the meter for the whole operation, including late or absent progress. Report how continuation, child identity and release of resources work. Identify the smallest production work independent of the pending choices.

## Log

- 2026-12-24T04:57Z started
- 2026-12-24T04:58Z The per-file Retry keeps the original item and direct parent proofs, but it has no record of later siblings. The whole-operation meter also needs an explicit end of the walk.
  - I will hold the next position and directory proofs in memory across a real full-volume wait, releasing the handles. The linked trial will check a clean copy, an explicit retry, changed paths and delayed or missing progress.
- 2026-12-24T05:00Z All eight Linux arm64 cases passed in four seconds on 3becc92a1. A real noSpace left two files and 32,780 bytes credited. Releasing space alone did nothing for 300 ms. An explicit Retry copied the missing 4 MiB, then the walk copied the last five bytes. The clean and resumed outputs matched at 4,227,089 bytes and included an empty folder.
  - The immediate destination parent still matched when the root had been replaced and Notes moved back inside it. The root check refused that retry. Swapping an already closed empty folder after the last file also kept the whole-operation meter below completion.
- 2026-12-24T05:01Z checked: Run the walk through a full destination and one explicit Retry. Check every resulting name and byte, including the next file after the retry. Compare a clean run and a changed destination. Keep earlier work intact and never retry automatically.
- 2026-12-24T05:01Z Repeated all nine Linux arm64 cases and matched the saved output exactly. A same-size edit of a completed file kept the item proof. The trial detected its changed timestamps before Retry and preserved the new bytes. This observation cannot prove what happened between publication and reading the item.
  - Held the genuine Retry progress until the fourth copy was active, then replayed it after completion. The queue discarded both late deliveries. Omitting the fourth file’s progress still gave the exact final count from its result. All fixture descriptors were released at each full-volume wait and after the walk.
- 2026-12-24T05:02Z A recording work host received a clear after each successful file even when later files were still unvisited. After all files copied, a replacement empty directory failed the final check while the child queue had no visible result. One folder job needs to own continuation, validation and progress across children.
  - Replay with bash build/t1236/replay. Further results and limits are in build/t1236/README.md. The bounded walk and progress adapter are scratch only. No folder command, publication, Stop or crash decision changed.
- 2026-12-24T05:02Z checked: Check real completion and failure against the meter for the whole operation, including late or absent progress. Report how continuation, child identity and release of resources work. Identify the smallest production work independent of the pending choices.
- 2026-12-24T05:02Z blocked: Awaiting Apps coordinator review of the nine Linux cases and the proposed scope of the folder job.
- 2026-12-24T05:03Z Verified the replay inputs and reran all nine Linux arm64 cases from 3becc92a1. The output matched byte for byte. The child queue cleared the work signal before the fourth file. A replaced empty folder could still cause the final check to fail after the last write.
- 2026-12-24T05:03Z done

## Result

After a full destination, one explicit Retry completed the third file and the walk copied the remaining five bytes. The clean and resumed folders both held 4,227,089 bytes. Retry left other writers’ files alone. A changed input or destination kept the meter from completing.

This was a private Linux trial. The folder needs one active transfer through the last directory check. Publication, Stop and recovery remain open.
