---
id: T1243
title: Settings — Check how large shared files are ranked on disk
status: in-progress
owner: Files dialog agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:16Z
parent: T802
---

## Goal

Check the current storage report against disk measurements for generated personal files. Distinguish a second name for a file from an independent copy, a clone and a copy held in history.

Give OS T803 evidence for the measurement contract before connecting the live service. Leave the pending design and the owner’s files alone.

## Done when

- [ ] Compare logical, allocated and shared space on generated Linux files, including a sparse file and a snapshot. Record which figures can be measured.
- [ ] Replay the measurements through the existing report. Identify any double counting, misleading ranking or mistaken promise of space returned by deletion and report the limits to T803.

## Log

- 2026-12-24T05:15Z started
- 2026-12-24T05:16Z StorageReport sorts supplied file rows by bytes and accepts a separate account files total. T813 covered sparse and repeated names with generated numbers. I will compare those inputs to physical data extents and actual changes after unlink on an isolated, uncompressed Btrfs volume.
