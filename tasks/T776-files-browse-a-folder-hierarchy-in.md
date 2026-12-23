---
id: T776
title: Files — Browse a folder hierarchy in adjacent columns
status: in-progress
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T11:58Z
parent: T775
---

## Goal

Use the current path and selected item to show adjacent folder columns. For the design round, start from generated data in Files. Coordinate the common view switch and sample with the Files actions agent.

Keep every column tied to the same directory and navigation model as list and icons. Track the active column and the selected path. Switching to an ancestor must discard any obsolete descendants.

## Done when

- [ ] Give the shared design sample a columns view with parent folders, child contents, file selection, long names and a narrow window. Preserve the original full names and keys.
- [ ] Connect to the real directory cache. Check movement between columns, Back and Forward, disappeared or replaced folders, partial reads, focus and keyboard navigation after design approval.
- [ ] Review with the other views and land on verified Linux results. No separate saved copy of the file hierarchy.

## Log

- 2026-12-23T11:55Z started: Coordinating the shared generated sample and navigation with T775. Exploring adjacent Kit lists for parent folders, current files and a selected child with keyboard navigation.
- 2026-12-23T11:58Z Agreed on the same T775 sample, 9e2d8aa29, and common path, rows, selection and visit props. Columns use the same sorting, icons, and generated useFolder data as the other views.
  - Kit confirmed an adjacent List per folder under a horizontal scroller. T779 covers bringing a panel into view and putting keyboard focus on the list inside it. The next pane should reveal without stealing focus when a user moves through the parent.
