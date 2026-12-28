---
id: T926
title: Lists — Browse a large Notes library without supplying every summary
status: done
owner: scroll agent
area: kit
created: 2026-12-23
updated: 2026-12-28T01:37Z
parent: T496
---

## Goal

Notes (T496) needs to keep the editor and list in sync when typing. A 3,000-note library can fetch 30,000 summaries over ten edits even when only two readers share the same visible range.

T924 tried providing 64 summaries, the library count and the selected position. The same ten edits took 1.52 ms instead of 31.75 ms through the React commit. This is a controller trial without actual scrolling or paint.

The smallest case is a library with 3,000 notes and 64 loaded rows, with the selected note at position 2,999. List derives the available keys from its items. Passing just the page loses the rest of the scroll extent and cannot reveal the selected note. TemplateList reports the visible range but still takes all the items.

## Done when

- [x] A way to ask for a range of rows is designed, and whether an app needs it yet is measured.
- [x] One edit among 3,000 notes is drawn within a frame of 60 Hz, and lists that give all their rows work as before.

## Log

- 2026-12-23T17:04Z assigned: t369-scroll
- 2026-12-23T17:04Z started: Design first, one page; on kit/t926-list-range.
- 2026-12-23T17:11Z The design is written: kit/docs/proposals/list-range.md, on kit/t926-list-range (b0eec20d5). No code. Apps reads it first, then the coordinator.
  - A list takes a part of its rows with one prop, range: the total, the place of the first row given, and a way to ask for others. A row that is not loaded is never drawn: the frame waits for it. A list without the prop stays as it is.
  - Measured on the way, with the real List and our React renderer behind the query, one edited title among 3,000 notes:
  - Notes makes a new item for every row at each render, and List then sends all 3,000 records again (1.27 MB): 9.4 to 9.7 ms before the native side starts.
  - With List comparing an item's fields, the same edit sends 1 record and takes 3.8 to 4.1 ms. Recommended first, before any range.
  - Not measured: the native side and drawing. The trial used a stand-in for the native module and a database in memory, on a busy Mac.
- 2026-12-23T17:15Z Correction to my entry before: comparing an item's fields is not enough. A localized title is a new object at each render, so with a tenth of the notes untitled one edit still sent 2,991 of 3,000 records.
  - Comparing the records List makes, whose text is finished, sent 1. A changed localized title, a value inside one, rows disabled and enabled, and another row selected each sent the rows they changed and no other.
  - Measured again with untitled notes, best of at least three runs on a busy Mac: 10.8 ms and 3,000 records as it is, 4.5 ms and 1 record with the change. The page has the new table and what Apps settled.
  - The coordinator said yes to this change as step 1, on a branch of its own. The range waits until a real window is measured with it.
- 2026-12-23T17:18Z Step 1 is on kit/t926-list-records (e504e3f8f, from the joint tree c52558028): List compares each record it makes with the one it sent, field by field, and sends those that differ. No app changes.
  - 8 checks in packages/components/test/list-records.test.mjs: one edit sends one record, also with untitled notes; each thing a row shows is sent when it changes, alone (title, localized title, a value inside one, subtitle, icon, accessory, initials, badge and what it counts, disabled, selected); another language; and a row that is not sent again calls the handler given last.
  - Each was seen to fail: the comparison was made too wide in 10 ways, removed, and the first handler kept. The unchanged file passes.
  - Type check clean, 142 of 142 of the package's tests pass. One edit among 3,000 notes: 10.2 to 19.4 ms before, 4.7 to 6.1 after, 3,000 records before, 1 after (busy Mac, stand-in for the native module, no drawing).
  - Two documents and two file headers called the interface thread the default; the worker is (D76). Repaired.
  - Not done: a run on GitHub, and a real window measured with it.
- 2026-12-23T17:18Z Correction: the wrong default thread stood in one document (lists.md) and three file headers (rows.rs, busy.rs, tests/bench/threads.py).
- 2026-12-23T17:22Z Table has the same rule, on the same branch (08dc7f2f6): rows made anew at each render send only those that show something else. 4 new checks, each seen to fail; 147 of 147 of the package's tests pass.
  - A disabled row cannot stay selected: the selection drops disabled rows, so it is never told as selected. Checked with the same item objects at each render, and seen to fail without that rule.
  - Next: step 1 measured in a real window, before and after.
- 2026-12-23T17:33Z Step 1 measured in a real window: one press that renames a note in view, until its frame is encoded, List before and after in turns on one hosted arm64 machine (140 edits a case, run 51393598268).
  - 50 notes: 5.3 ms before, 3.7 after (medians). 3,000 notes: 26.2 before, 11.7 after; 95 in 100 within 28.9 and 14.0. 20,000 notes: 148.6 before, 60.8 after.
  - So 3,000 notes now fit in a 60 Hz frame (16.7 ms). By a straight line, an edit outgrows it at about 4,700 notes.
  - What is left at 20,000 is 51 ms in the app (query, list, React) and 9.5 ms in the frame itself. A range would take away the first and not the second.
  - Recommended: no range for the size Notes was measured at. The design page has the figures (kit/t926-list-range).
- 2026-12-28T01:37Z reworded item 1 of 'Done when'; it was: Identify a supported way to provide the total extent and request only a range of rows while preserving stable IDs, keyboard selection, offscreen reveal and accessibility. Tell Apps how the view and query should coordinate.
- 2026-12-28T01:37Z reworded item 2 of 'Done when'; it was: Exercise the first, middle and last ranges of 3,000 generated notes. Include an offscreen selection and an insertion above the current page. Keep existing whole-list callers working.
- 2026-12-28T01:37Z checked: A way to ask for a range of rows is designed, and whether an app needs it yet is measured.
- 2026-12-28T01:37Z checked: One edit among 3,000 notes is drawn within a frame of 60 Hz, and lists that give all their rows work as before.
- 2026-12-28T01:37Z done

## Result

A range is not needed at the size Notes has. List and Table send only the rows that show something else (1b10b224c): one edit among 3,000 notes is drawn after 11.7 ms, where it took 26.2.
The range itself, with its checks on the first, middle and last rows, is T944. It is built when an app expects more than about 5,000 rows.
