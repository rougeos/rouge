---
id: T1863
title: Files — Check a restored window when storage cannot fit a fresh one
status: in-progress
owner: Files launch agent
area: apps
created: 2026-12-27
updated: 2026-12-27T00:20Z
parent: T1207
---

## Goal

T1206 found that a full database could refuse a fresh browser while a saved window could still open. Kit changed its database lock in T1694 and Files now handles overlapping Open and Restore requests in T1841. Check the current launch path before deciding whether a separate window database is needed.

Use the generated T1206 and launch fixtures and an isolated SQLite page limit under build only. Compare the reviewed T1841 files and the current base. Do not fill a real volume, touch existing databases or open a window.

## Done when

- [ ] Measure a fresh launch, a saved launch, an overlapping request and a Close while a write is refused. Check that the saved folder, selection and placement survive and evidence of a failed request is accurate. Distinguish lock refusal from a real SQLite full error.
- [ ] After allowing writes, check a fresh explicit launch without repeating a rejected command. Provide a bounded replay and name concrete defects or differences from T1206. Leave the window storage decision and design to T1207.

## Log

- 2026-12-27T00:19Z started
- 2026-12-27T00:20Z Pinned the base at b21f66278. Files differs from 5e39f6fec only in the launch handler and its tests. The Kit packages match.
  - Reusing the T1841 recording host with a null browser view. A per-connection page cap tests SQLite full. A second Kit connection in the same process holds a write lock for the separate busy control.
