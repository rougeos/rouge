---
id: T1242
title: Files — Keep a whole folder active across real copies and Retry
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:16Z
parent: T797
---

## Goal

The private T1236 walk copied the remaining files after Retry but reported a break in work between files. T1237 addressed the queue using a controlled producer. Join them in one end-to-end trial on Linux.

Use a single job for the folder. Feed it actual results from the existing producer and the final directory checks. Keep this in a private fixture. Leave publication, conflict choices, Stop, crash recovery and the desktop commands alone.

## Done when

- [x] Track the work signal and transfer window through actual short files, a full destination, a deliberate Retry and a final directory change. A failure after the last file must remain visible. Check any gap or early completion against the old behavior.
- [x] Measure elapsed time and report actual byte counts, speeds where measured and which inputs are controlled. Identify what is needed to carry the current walk into Files without another decision. Preserve sources and other writers’ files.

## Log

- 2026-12-24T05:12Z started
- 2026-12-24T05:12Z The signed queue can hold one producer promise across the walk. Reusing the generated T1236 source and two private tmpfs volumes.
  - I will record the real Kit work messages at a controlled host and observe the Files transfer window reason after every notification. No desktop action or cleanup policy is part of this trial.
- 2026-12-24T05:14Z All eleven Linux arm64 pilot cases passed using the Files producer for every leaf. Kit sent one announcement and one clear for the clean copy. It kept the transfer active through the last directory check, including Finish Then Quit.
  - A child conflict kept work and 32,780 bytes. The existing conflict label referred to Projects, the root, while the sizes were for the nested byte name. A future folder command needs the exact child choice before using the conflict actions.
- 2026-12-24T05:15Z Repeated eleven Linux arm64 cases twice on 81b3b9c54. All leaf results and counts matched the nine original T1236 cases. A clean transfer took 8 to 13 ms and one work hold instead of four. A real full disk kept 32,780 bytes until explicit Retry. The same trial on the parent lost all 32,780.
  - A changed directory after the last write left a visible failure and 4,227,089 bytes without a completed fraction. Finish Then Quit waited through final checking. A paced sample peaked at 3.75 MB/s. Unpaced copies ended before speed was measurable. Sources and competing files survived.
  - The generated cursor, user actions and host transport were controlled. Actual Kit work calls, file operations and queue readings were observed. Replay, limits and the child conflict issue are in build/t1242. No blocker for joint verification of the queue.
- 2026-12-24T05:15Z checked: Track the work signal and transfer window through actual short files, a full destination, a deliberate Retry and a final directory change. A failure after the last file must remain visible. Check any gap or early completion against the old behavior.
- 2026-12-24T05:15Z checked: Measure elapsed time and report actual byte counts, speeds where measured and which inputs are controlled. Identify what is needed to carry the current walk into Files without another decision. Preserve sources and other writers’ files.
- 2026-12-24T05:15Z blocked: Awaiting Apps coordinator review of the generated Linux trial.
- 2026-12-24T05:16Z Coordinator verified the input digests, replayed eleven cases and checked against the nine earlier T1236 outcomes. The previous queue lost 32,780 confirmed bytes on the full disk. The new one retained them.
  - The paced copy reached 3.73 MB/s. The clean run finished in 8.2 ms with no rate sample. A late directory change preserved the failure after the last byte.
- 2026-12-24T05:16Z done

## Result

A single transfer stayed active across four files and the last directory check. Retry and a clean copy both produced 4,227,089 bytes. Finish Then Quit waited until checking ended.

Generated Linux arm64 trial with real files and a controlled window host. T1244 follows the child conflict that was labeled with the root name. Folder commands remain disabled.
