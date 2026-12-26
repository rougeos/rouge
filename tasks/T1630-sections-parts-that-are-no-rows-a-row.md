---
id: T1630
title: Sections: parts that are no rows, a row that acts, and a status that is read out
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T12:03Z
parent: T1589
---

## Goal

Three things the Settings design (T372) still builds for itself around the library's section (T1589):

- a part that is no row, such as a chart or the storage bar, does not know its place in the group;
- a row that does something at once, instead of opening a page, still shows the chevron;
- a status that changes in a row is not told to a screen reader.

## Done when

- [ ] A part of a section that is no row (a chart, a storage bar) gets the section's edges and lines right in first, middle and last place
- [ ] A row can act without opening a page: no chevron, read as a button
- [ ] A status line that changes is told to a screen reader once
