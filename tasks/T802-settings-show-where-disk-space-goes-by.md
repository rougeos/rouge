---
id: T802
title: Settings — Show where disk space goes by app, file and user
status: in-progress
owner: apps-t498
area: apps
created: 2026-12-23
updated: 2026-12-23T12:23Z
parent: T498
---

## Goal

The owner, 2026-12-23

“For settings: good storage management (to understand what takes space, what apps, what files, what users, and so on).”

Start with a storage overview and interactive drill-downs on generated data. Distinguish installed app size, private data, retained data and cache. Find large personal files and reveal their location. Keep other users’ contents private.

## Done when

- [ ] Try a capacity breakdown with figures that reconcile, largest apps and files first, per-user totals and a return path. Distinguish space used from space a person could free and show unknown or incomplete readings.
- [ ] Coordinate the T372 Settings design and OS accounting. Keep this review read-only. Review cleanup actions separately. Connect authorized real sources and verify the installed screen and both architectures.

## Log

- 2026-12-23T12:20Z started: Coordinating a read-only storage view with the T372 designer and T803. All examples use generated data.
- 2026-12-23T12:21Z Agreed with T372 on a Storage section below the capacity bar, 572 points wide. App, file and people views stay inside that design.
  - Proposed separate totals for shared data, space used and space a person could free to OS T803. No live data or destructive actions.
- 2026-12-23T12:22Z The T372 designer proposed six categories. Trash counts under Your Files and shared app resources count once under Apps. T805 covers visibility of other accounts.
  - The current base has no matching local host. Using kit/t802-storage-preview from f0c1236a6 for offscreen work with its matching host, the loader fix and the same canvas source as main. No native build.
- 2026-12-23T12:23Z OS T803 found that the disk can look full because free space is assigned in advance. Show the person’s available space and disk capacity separately.
  - Rank personal files by space on disk. Leave out Trash and File History until measured. T805 still holds the visibility choice.
