---
id: T924
title: Notes — Limit summary reads during synchronous edits
status: done
owner: Notes data agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:02Z
parent: T496
---

## Goal

T923 found that a burst of ten edits reread 30,000 summaries in a library of 3,000 notes. The two readers already shared queries. A separate summary dependency could miss writes.

Try reading only the rows a list needs. Keep SQLite authoritative and keep the editor and list in sync at the next render. Use the real table dependency.

Work in isolation from the layout review. Leave the preview, schema and installed app unchanged.

## Done when

- [x] Compare the current list query with a bounded read on generated small and large libraries. Record SQLite rows, latency and reader reuse inside and beyond the summary.
- [x] Demonstrate immediate updates through scrolling, selection changes, a second writer naming only the notes table, a failed write and a retry. Report any Kit dependency or reason to reject the approach.

## Log

- 2026-12-23T17:00Z started
- 2026-12-23T17:00Z Kit List requires all items and resolves reveal against their IDs. TemplateList exposes the visible range but needs all records. VirtualList also takes all items. The experiment will supply ranges directly to the controller and check whole-library counts and selection positions without opening a window.
- 2026-12-23T17:01Z With 3,000 notes and 80 edits per case, the original median and p95 were 3.15 and 4.01 ms inside the preview, 3.02 and 3.70 ms beyond. Reading 64 summaries and a count with selection position took 0.20 and 0.30 ms inside, 0.20 and 0.43 ms beyond. At 50 notes the median rose from 0.09 to 0.11 ms.
  - A ten-edit burst with two readers on one range went from 30,000 summaries in 31.75 ms to 640 summaries in 1.52 ms. Both shared every query. The count and position query adds one result row per edit and still visits index entries.
- 2026-12-23T17:01Z checked: Compare the current list query with a bounded read on generated small and large libraries. Record SQLite rows, latency and reader reuse inside and beyond the summary.
- 2026-12-23T17:02Z Both readers matched SQLite on each commit across 46 page transitions (median 0.15 ms, p95 0.31 ms), selections at both ends and outside both ranges, creation and insertion, edits at Unicode points 120 and 121, notes-only writes and retry after an aborted save. The draft remained with the editor that failed.
  - Distinct ranges read one page each. Editing in the same turn as scrolling also reread the retired page until Kit cleaned up in a microtask. No delay was added to writes.
  - Controller evidence only. Kit needs a List that supports a total count, range requests, row identity and offscreen reveal before this can preserve navigation. Count, selected position and deep offsets still scale with index entries. The schema, preview and application are unchanged.
- 2026-12-23T17:02Z checked: Demonstrate immediate updates through scrolling, selection changes, a second writer naming only the notes table, a failed write and a retry. Report any Kit dependency or reason to reject the approach.
- 2026-12-23T17:02Z Reviewed the bounded SQL and the 46 range changes, including a write before subscription cleanup. The query keeps its real dependencies. A page by itself loses the rest of the scroll range in Kit List. Asked Kit for T926.
- 2026-12-23T17:02Z done

## Result

A 64-row read preserved synchronous updates in the controller trial. At 3,000 notes the median edit beyond the summary fell from 3.02 ms to 0.20 ms. At 50 notes it rose from 0.09 to 0.11 ms. T926 tracks navigation across the whole library before adoption.
