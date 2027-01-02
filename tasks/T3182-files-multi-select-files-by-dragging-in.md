---
id: T3182
title: Files: multi-select files by dragging in icon view (marquee) and list view (without rect)
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T01:43Z
blocked: Waiting on IconGrid and Table drag-selection support in T3181
---

## Goal

Wire drag-to-select multiple files in Files' icon view (FilesIcons / IconGrid, with marquee rectangle) and list view (FilesTable and TrashTable / Table, Finder-style without a selection rectangle), blocked on the library support in T3181.

The owner, 2027-01-01: "Needed in Files: select multiple files through drag and select in icon view. Also in list view, but without the rect (like finder)."

Ensure drag-selection works smoothly alongside existing Files behaviors: dragging selected files out (T2888/T3143), Copy/Paste/Trash of the selected group, Cmd/Shift multi-select, inline rename, empty-space click to clear selection, and auto-scroll in long folders.

## Done when

- [ ] Files icon view supports marquee drag-selection across multiple files (including auto-scroll and Cmd/Shift)
- [ ] Files list view (and Trash list view) supports Finder-style drag-selection without a rectangle while preserving row drag-out
- [ ] Verified in Files tests on both architectures and on real hardware

## Log

- 2027-01-02T01:42Z blocked: Waiting on IconGrid and Table drag-selection support in T3181
- 2027-01-02T01:43Z Read in the code; what Files needs is with Kit for T3181.
  - Kit takes T3181 as its first library work after desktop 97, so this is for 98.
  - In the list, the icon and the name drag the file, and the rest of a row sweeps. Without that, a full folder has no place to begin.
  - Files saves its selection at each change. While the pointer moves it must only draw, and save once at the end.
  - Trash selects one item at a time today. Selecting several there first needs Put Back and Delete Immediately for several items: that part is ours, and can be built before T3181.
