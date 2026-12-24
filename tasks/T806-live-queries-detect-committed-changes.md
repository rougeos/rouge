---
id: T806
title: Live queries — Detect committed changes while a second writer stays open
status: done
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T16:21Z
parent: T497
---

## Goal

T497 observed an external SQLite commit with data_version advancing from 2 to 3. On macOS the WAL directory watch did not signal for 1,005 ms while the other process kept its connection open. Closing the writer refreshed the view at 1,256 ms. Two connections in one process stayed stale for at least 2,027 ms.

## Done when

- [x] Reproduce with generated data and check other supported platforms. Preserve the synchronous in-process update path and shared reads.
- [x] Agree how to recover missed events while a reader is subscribed. Keep idle cost bounded and stop monitoring after the last reader leaves.

## Log

- 2026-12-23T12:24Z assigned: t298-bar-pictures
- 2026-12-23T12:28Z started
- 2026-12-23T12:29Z Reproduced, and the cause is named (generated data, WAL, a writer that keeps its connection open).
  - On macOS the watch on the database's folder says nothing for 1.5 s after a commit, in another process or on a second connection in this one; it speaks 11 ms after the writer closes. A watch on the -wal file itself tells of each commit within about 1 ms, also after a checkpoint.
  - On Linux (arm64) both tell of each commit within 4 ms.
  - Node watches a folder on macOS through FSEvents, which reports a file once its writer closes it, and a file through kqueue, which reports each write.
  - Next: commits that the checks after an event could still miss, on both platforms.
- 2026-12-23T12:47Z Repaired and pushed: 0c31e7192 on kit/t806-second-writer.
  - Two faults, not one:
  - macOS: the watch was on the folder, which tells of a file only once its writer closes it. It is now on the database's log (-wal), which tells of each write.
  - Both systems: the checks came 5, 50 and 250 ms after a first write and took no notice of later ones, so a commit near the last check was lost until the next write: 5 of 160 rounds with a real writer. A write during the checks now starts them again, and two more follow at 1 and 4 s, for a writer whose disk is slow.
  - With the repair a real writer in another process lost 0 of 400 commits (macOS and Linux arm64, synchronous NORMAL and FULL), seen after 5 to 19 ms at the median.
  - Nothing runs while nothing is written, nor without a reader: the watch closes with the last one, and the first one reads what was committed meanwhile.
  - Where the log cannot be watched, it is checked once a second while there is a reader.
  - Tests: 14 new ones in external.test.mjs. Each part of the repair was taken out in turn, and a test failed each time. Under load on Linux, external.test.mjs passed 100 of 100.
  - Not checked: x86_64, and an app with a window.
- 2026-12-23T12:47Z checked: Reproduce with generated data and check other supported platforms. Preserve the synchronous in-process update path and shared reads.
- 2026-12-23T12:48Z checked: Agree how to recover missed events while a reader is subscribed. Keep idle cost bounded and stop monitoring after the last reader leaves.
- 2026-12-23T12:48Z The coordinator agrees to item 2 as built: no regular check while all is well, five short checks in 4 s after each write to the log, nothing without a reader, and one check a second only when the system refuses the watch, said once in the app's log. The limit is accepted: a commit that becomes readable more than 4 s after its last write shows with the next one. Its run is the joint one 1223s, with macOS.
- 2026-12-23T12:49Z Under load on Linux, live.test.mjs passed 100 of 100 too.
- 2026-12-23T14:29Z Joint run 1223s (51336207434), which has this change, is green on arm64 and macOS. On x86_64 its unit tests, the part not checked before, pass too.
  - One x86_64 line failed, decoded-pixels.many.gone. It is not from this change: that test's app uses no live query, and the board has it as a check that fails by chance, handled elsewhere.
  - Not on main yet. The later joint runs carry it as well. Still not tried: an app with a window.
- 2026-12-23T15:00Z done
- 2026-12-23T16:17Z Its test with another process failed once on x86_64, in another task's run (51368569000): the first commit was not seen in 30 s. Looking at it.
  - Likely the test and not the watch: the test's clock runs much faster than real time, so its checks can all be over before a slow disk has taken the commit. An app has 4 s.
  - kit/t806-slow-commit (5381ef599) keeps the test's clock to real time. The hosted job gh-51379483627 runs both tests with the disk's sync made slower, to prove or refute this.
- 2026-12-23T16:19Z The coordinator lands 5381ef599 once the hosted job shows main's test failing with the same words and the new one passing. No task of its own.
- 2026-12-23T16:21Z Proved in the hosted job gh-51379483627 (x86_64). With each disk sync 100, 400 or 1000 ms slower, main's test fails each time with the same words as in the run, and the new one passes at all three.
  - With the disk as it is, both pass, 25 times each under load: the failure did not come by itself. That a slow disk was the cause in that run is likely, not shown.
  - 5381ef599 on kit/t806-slow-commit is ready to land: the test only.

## Result

On main as 09633d968. Run 51347768497, green on arm64, x86_64 and macOS, read by the coordinator; main equals the tested tree.
