---
id: T926
title: Lists — Browse a large Notes library without supplying every summary
status: queued
owner: kit coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T17:02Z
parent: T496
---

## Goal

Notes (T496) needs to keep the editor and list in sync when typing. A 3,000-note library can fetch 30,000 summaries over ten edits even when only two readers share the same visible range.

T924 tried providing 64 summaries, the library count and the selected position. The same ten edits took 1.52 ms instead of 31.75 ms through the React commit. This is a controller trial without actual scrolling or paint.

The smallest case is a library with 3,000 notes and 64 loaded rows, with the selected note at position 2,999. List derives the available keys from its items. Passing just the page loses the rest of the scroll extent and cannot reveal the selected note. TemplateList reports the visible range but still takes all the items.

## Done when

- [ ] Identify a supported way to provide the total extent and request only a range of rows while preserving stable IDs, keyboard selection, offscreen reveal and accessibility. Tell Apps how the view and query should coordinate.
- [ ] Exercise the first, middle and last ranges of 3,000 generated notes. Include an offscreen selection and an insertion above the current page. Keep existing whole-list callers working.
