---
id: T2888
title: Drags: files dragged out of a table and an icon grid, and a place that shows it takes them
status: in-progress
owner: t2888-drag-files
area: kit
created: 2026-12-31
updated: 2026-12-31T07:42Z
parent: T1627
---

## Goal

A file can be dragged from a Files window onto something outside it, such as the Trash in the dock (T2884) or a folder there (T2856).

Today a row of a `List` and any single element can be dragged out (T1627). Files shows its items in a `Table` and an icon grid, which cannot offer theirs yet. Something that takes a drop is told only as the drop happens, so it cannot show that it would take the files.

## Done when

- [ ] A row of a Table and an item of the icon grid can be dragged out of the window; one that is selected takes every selected item with it
- [ ] What takes a drop hears that a drag it could take came over it and left, so that it can show it
- [ ] The dock, which is not a window, takes files dragged from an app's window, seen in a check with a drop, Escape and a drop beside it
- [ ] docs/drags.md says it, an entry in kit/docs/changes/ is written and Apps is told

## Log

- 2026-12-31T07:38Z assigned: t2888-drag-files
- 2026-12-31T07:42Z started
- 2026-12-31T07:42Z Offer on Table rows and IconGrid items written, with the whole-selection rule for Table, IconGrid and List (kit/t2888-drag-files). Checks started on hosted runners.
