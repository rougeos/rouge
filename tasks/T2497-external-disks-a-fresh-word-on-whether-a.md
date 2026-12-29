---
id: T2497
title: External disks: a fresh word on whether a disk can be taken out
status: in-progress
owner: t2315-between-people
area: kit
created: 2026-12-29
updated: 2026-12-29T00:19Z
parent: T2035
---

## Goal

Since the base system's twenty-second image a disk says by itself whether it can be taken out without an eject (`taking_out`, T2305).

The base's rule: read the file again when the sentence is drawn, not only when the watch says something. Somebody else at the computer may have opened the disk a moment before, and a late watch would leave "Safe to unplug" standing.

`disks.state` in `@rouge-kit/system` is the watch alone. Files needs the other half for its sidebar (T2031), asked for by the apps' coordinator on 2026-12-29.

## Done when

- [x] An app can ask, at the moment it draws the sentence, whether a disk is safe to take out as it stands: the file is read afresh, and only the same number (`since`) with `safe` is a yes
- [x] A watch that is late, a file that is older than what was told, no disk service and an older service each give no yes, with a check for each that was seen red
- [x] The apps' coordinator has the call and its example in kit/docs/changes

## Log

- 2026-12-29T00:06Z started
- 2026-12-29T00:18Z checked: An app can ask, at the moment it draws the sentence, whether a disk is safe to take out as it stands: the file is read afresh, and only the same number (`since`) with `safe` is a yes
- 2026-12-29T00:18Z checked: A watch that is late, a file that is older than what was told, no disk service and an older service each give no yes, with a check for each that was seen red
- 2026-12-29T00:18Z Checked and handed in: job gh-52414327401 on f0285dd18a (BASE 942c0086d9) is green.
  - Both disk test files three times with the native module: 68 pass, 0 fail, 1 skipped each time (it waits for the base's words for several people, and is older than this piece).
  - The whole of packages/system: 580 pass, 0 fail, 3 skipped. The Files app's folderCache test: 57 pass.
  - The page's example passes the type check, and a deliberately wrong copy of it is refused.
  - 11 faults put in one at a time, each caught.
  - It merges without conflict into kit/joint-68 at f1fb618f89.
  - Not tried: against the real disk service on an image.
  - Item 3 is ticked when the apps' coordinator is told, at the landing; the entry is kit/docs/changes/2026-12-29-T2497.md.
- 2026-12-29T00:19Z Read by the coordinator, in the 68th joint tree.
- 2026-12-29T00:19Z checked: The apps' coordinator has the call and its example in kit/docs/changes
- 2026-12-29T00:19Z The apps' coordinator was told of the call, its example and the entry, by message. The piece is in kit/joint-68 (3e45ed53c8) and comes to main with it.
