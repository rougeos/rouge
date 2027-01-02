---
id: T3182
title: Files: multi-select files by dragging in icon view (marquee) and list view (without rect)
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T04:47Z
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
- 2027-01-02T04:05Z Several items in Trash: built on kit/t3182-trash-several, read by the coordinator and by an independent reader. It is not in desktop 98 yet.
  - Right as built: what is confirmed is fixed by identity and checked again at each removal; items hidden by a search, later arrivals and a second window’s removals are handled; no move overwrites anything.
  - Being repaired first: an open row menu keeps names, not items, so an item that took a name meanwhile could be deleted in its place. Rare, and older than this work for a single item.
  - Also: Put Back could stop answering after Trash was left at the wrong moment; a report gave a reason for items that were never tried; a quick second press could answer the next question; a folder goes back before what came out of it.
- 2027-01-02T04:13Z Repaired the independent reader's findings 1 to 8 (4b is left as it is, known: an external disk opened from the sidebar while items are being put back unmounts the view, and the run's result is not said). Unit tests 1109 pass, 0 fail, 176 skipped; the 19 tests that are new or changed for this fail without the change. Pushed; the window check on both processors is next.
- 2027-01-02T04:16Z Handed off: head c010a19228 holds the review repairs; the window check on both processors is started at it and not yet read. Details for the next agent are in the untracked build/apps/handoff/.
- 2027-01-02T04:20Z A new session of the coordinator has read useTrash.ts at c010a19228: every way out but an open question ends the run, and leaving the view with a question open ends it too. No fault found.
  - A second independent reader is at work on the whole change, and the window check runs on both processors.
  - Joined with T3189 in a trial, only the two translation files conflict.
- 2027-01-02T04:28Z The independent reader found nothing that deletes, loses or overwrites an item that was not confirmed. Its two faults to repair before landing are repaired, with the guard of the delete report.
  - Where the window could not be saved after items went back (a full disk), Put Back stayed off. It is released now, and nothing false is said.
  - After Cancel at Keep Both, a quick second press could dismiss the report of what failed unread. Question and report are two dialogs now, and the delete report holds such a press too.
  - The new tests fail on the old source. Files: 1114 pass, 0 fail, 176 skipped (Linux only).
  - The window check at c010a19228 passed on x86_64 (gh-53246700590): 406 PASS, 0 FAIL, 0 UNJUDGED, 27 of them for several items. arm64 is still running. Both run again on the joined branch.
  - Left as they are, small: two items of one name, folder and minute read the same in a report; a report does not always say that the person left, or that Trash went away after another failure; folder and date are joined by a comma outside the translations; the delete report says it could not confirm if only saving the window failed (older than this).
- 2027-01-02T04:47Z Several items in Trash is on kit/apps-98 at 1cd50f7205, with the repairs, for desktop 98.
  - The whole of files-home and all of Files' tests passed there on both processors: arm64 gh-53248637812 and x86_64 gh-53248637790, each 410 PASS, 0 FAIL, 0 UNJUDGED, and 1289 tests with 0 failures. Pictures looked at, light and dark.
  - What is left of this task is selecting by dragging, which waits for Kit's T3181.
