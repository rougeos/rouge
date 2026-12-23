---
id: T926
title: Lists — Browse a large Notes library without supplying every summary
status: in-progress
owner: scroll agent
area: kit
created: 2026-12-23
updated: 2026-12-23T17:15Z
parent: T496
---

## Goal

Notes (T496) needs to keep the editor and list in sync when typing. A 3,000-note library can fetch 30,000 summaries over ten edits even when only two readers share the same visible range.

T924 tried providing 64 summaries, the library count and the selected position. The same ten edits took 1.52 ms instead of 31.75 ms through the React commit. This is a controller trial without actual scrolling or paint.

The smallest case is a library with 3,000 notes and 64 loaded rows, with the selected note at position 2,999. List derives the available keys from its items. Passing just the page loses the rest of the scroll extent and cannot reveal the selected note. TemplateList reports the visible range but still takes all the items.

## Done when

- [ ] Identify a supported way to provide the total extent and request only a range of rows while preserving stable IDs, keyboard selection, offscreen reveal and accessibility. Tell Apps how the view and query should coordinate.
- [ ] Exercise the first, middle and last ranges of 3,000 generated notes. Include an offscreen selection and an insertion above the current page. Keep existing whole-list callers working.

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
