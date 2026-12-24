---
id: T1243
title: Settings — Check how large shared files are ranked on disk
status: done
owner: Files dialog agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:19Z
parent: T802
---

## Goal

Check the current storage report against disk measurements for generated personal files. Distinguish a second name for a file from an independent copy, a clone and a copy held in history.

Give OS T803 evidence for the measurement contract before connecting the live service. Leave the pending design and the owner’s files alone.

## Done when

- [x] Compare logical, allocated and shared space on generated Linux files, including a sparse file and a snapshot. Record which figures can be measured.
- [x] Replay the measurements through the existing report. Identify any double counting, misleading ranking or mistaken promise of space returned by deletion and report the limits to T803.

## Log

- 2026-12-24T05:15Z started
- 2026-12-24T05:16Z StorageReport sorts supplied file rows by bytes and accepts a separate account files total. T813 covered sparse and repeated names with generated numbers. I will compare those inputs to physical data extents and actual changes after unlink on an isolated, uncompressed Btrfs volume.
- 2026-12-24T05:18Z An isolated 160 MiB Btrfs volume held 16 MiB plus 8 KiB of distinct data at first. Adding allocations across names gave 32 MiB plus 8 KiB. Grouping hard links still left 24 MiB plus 8 KiB because a clone shared all 8 MiB with its source.
  - A 96 MiB sparse file occupied 8 KiB. Snapshot creation kept data bytes unchanged. After a 2 MiB edit to the clone, removing its name released only those 2 MiB of data.
- 2026-12-24T05:18Z checked: Compare logical, allocated and shared space on generated Linux files, including a sparse file and a snapshot. Record which figures can be measured.
- 2026-12-24T05:19Z Ten readings passed through the current Settings report. Seven entries with distinct IDs appeared. Giving two names the same file ID hid every row. One row per object gave five.
  - The report ranks supplied allocation and makes no deletion estimate. A 5 MiB file returned more than any 8 MiB entry here. Each of its two names showed 5 MiB exclusive, yet removing the first released nothing.
  - A total grouped by file passed the account limit while counting 8 MiB twice. T803 needs separate entry and object identity, referenced allocation and logical length, and independently measured totals that count shared data once. Partial coverage must stay explicit. Evidence and replay in build/t1243.
- 2026-12-24T05:19Z checked: Replay the measurements through the existing report. Identify any double counting, misleading ranking or mistaken promise of space returned by deletion and report the limits to T803.
- 2026-12-24T05:19Z Coordinator reviewed the readers and replayed ten stages on a new 160 MiB uncompressed Btrfs image. Every byte of the resulting report matched the earlier run. No guest mount or scratch image remained. Sent the measurement and identity requirements to OS for T803.
- 2026-12-24T05:19Z done

## Result

Ten measurements and report replays matched. A 96 MiB sparse file used 8 KiB. Two names for a 5 MiB file each showed its allocation, but only removing the last name freed the 5 MiB. A snapshot held another deleted file.

OS received the requirements for distinct entry IDs and independently measured totals in T803. The trial covered generated uncompressed files only. How the live service attributes shared data is still open.
