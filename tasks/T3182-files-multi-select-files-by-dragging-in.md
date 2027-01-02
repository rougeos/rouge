---
id: T3182
title: Files: multi-select files by dragging in icon view (marquee) and list view (without rect)
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T03:59Z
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
- 2027-01-02T03:23Z started
- 2027-01-02T03:25Z Plan for the Trash part (agent apps-t3182, branch kit/t3182-trash-several, from kit/apps-98).
  - No service or library change is needed.
  - Table is already a multiple selection (Control/Command, Shift, Shift with arrows, Mod+A, the row menu's rows): Trash only stops asking for 'single' and gets Select All as the folder list has it.
  - Removal takes a list already (confirmTrash, removeTrashed, per item: removed, gone, left); Put Back takes one item (putBack), so useTrash loops over it, as Undo does.
  - Files: useTrash.ts, useTrashRemoval.ts, trashTable.tsx, trashDialog.tsx, removalDialog.tsx, filesBrowser.tsx, files.canvas.tsx, locales, test/trashView.test.mjs, test/check.py.
  - Half-done: Put Back goes on past an item that cannot go back and stops only with no Trash or no answer; taken names are asked after the rest, one at a time; the ones not put back are named and stay selected. Delete of several names what is left. Empty Trash's words stay.
- 2027-01-02T03:38Z Trash part built and pushed on kit/t3182-trash-several (541f274051, fa6afa99d5). Mac: types pass, Files unit tests 1092 pass, 176 skipped (Linux only); 17 tests fail without the change. files-home started hosted: arm64 gh-53243144969, x86_64 gh-53243150631.
- 2027-01-02T03:58Z Trash part ready for review on kit/t3182-trash-several, head 2d4c96c2f8.
  - files-home passed hosted at fa6afa99d5: arm64 gh-53243144969 and x86_64 gh-53243150631, each 396 PASS, 0 FAIL, 0 UNJUDGED, 17 of them the new Trash checks (head adds canvas entries only).
  - On the Mac: types, unit tests 1092 pass and 176 skipped, plan_test and imports_test pass.
  - Stills of the question and menu, light and dark, looked at.
  - The dragging part of this task still waits on T3181.
- 2027-01-02T03:59Z Coordinator's review taken: merging kit/apps-98, fixing the two faults in advance(), subtitle as folders, two window cases, spec lines, flake counts.
