---
id: T806
title: Live queries — Detect committed changes while a second writer stays open
status: in-progress
owner: t298-bar-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T12:29Z
parent: T497
---

## Goal

T497 observed an external SQLite commit with data_version advancing from 2 to 3. On macOS the WAL directory watch did not signal for 1,005 ms while the other process kept its connection open. Closing the writer refreshed the view at 1,256 ms. Two connections in one process stayed stale for at least 2,027 ms.

## Done when

- [ ] Reproduce with generated data and check other supported platforms. Preserve the synchronous in-process update path and shared reads.
- [ ] Agree how to recover missed events while a reader is subscribed. Keep idle cost bounded and stop monitoring after the last reader leaves.

## Log

- 2026-12-23T12:24Z assigned: t298-bar-pictures
- 2026-12-23T12:28Z started
- 2026-12-23T12:29Z Reproduced, and the cause is named (generated data, WAL, a writer that keeps its connection open).
  - On macOS the watch on the database's folder says nothing for 1.5 s after a commit, in another process or on a second connection in this one; it speaks 11 ms after the writer closes. A watch on the -wal file itself tells of each commit within about 1 ms, also after a checkpoint.
  - On Linux (arm64) both tell of each commit within 4 ms.
  - Node watches a folder on macOS through FSEvents, which reports a file once its writer closes it, and a file through kqueue, which reports each write.
  - Next: commits that the checks after an event could still miss, on both platforms.
