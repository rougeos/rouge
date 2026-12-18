---
id: T191
title: Table: a pressed header hides its separators, resizable columns, lighter secondary columns in Files
status: in-progress
owner: table agent
area: kit
created: 2026-12-18
updated: 2026-12-18T11:07Z
---

## Goal

The owner, 2026-12-18: "Table feedback: 1. Pressed header should hide separators. 2. Columns should have an option to be resizable (parent app is responsible for storing values). 3. In Files apps, the columns other than icon and name should be slightly lighter color."

## Done when

- [ ] A pressed column header hides the separators on both of its sides for as long as it is pressed, as joined buttons do for a pressed member; nothing changes on hover; a check holds it
- [ ] A table's columns can be made resizable: a column is dragged by its header's trailing separator, with a minimum and an optional maximum width; the widths are given by the app and every change is reported to it (the table stores nothing between runs); the resize cursor; keyboard and accessibility for it proposed; a canvas entry and checks (a drag changes the width by the drag's distance, the minimum holds, the other columns keep their widths, 10,000 rows stay smooth)
- [ ] In the Files window, the columns other than the icon and the name are drawn in a slightly lighter ink than the name, in rows at rest and in a selected row in a way that still reads, light and dark; the ink is one of our tokens, named in the report
- [ ] The workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T10:19Z started
- 2026-12-18T10:27Z Item 1: header separators moved between the header cells and given adjacent-active: (the joined buttons' mechanism, reused as is; no backend change for it). Today a sortable header fills on press and sorts on release; one that does not sort takes no press: both kept. Pixel check in the tables part (four-column table r, light and dark). Item 2 will add a small protocol op (sv: set a shared value from the interface) and a cursor prop on elements; group_press.rs is not touched.
- 2026-12-18T10:32Z Item 2 built on scratch branch kit/t191-wip (clean commits go to kit/t191 at the end): columns take isResizable, minWidth, maxWidth; the table takes onColumnResize(column, width). Rows follow through bind (w) to a shared value per column that the table sets with a new protocol op, sv (native.setValue), so no row is rendered again; elements take a cursor prop (col-resize). Item 3 drafted: column tone secondary, Files sets it on Date Modified, Size, Kind.
- 2026-12-18T10:40Z Remote checks on the WIP: header press 12/12 pass (light, dark); resize drag/min/max/remount/no-sort/same-frame checks pass; a drag over 10,000 rows: 22 frames, update+encode p50 3.1 ms, p95 5.4 ms, max 6.5 ms (software painter, remote machine); prototypes part 0 failures before the new Files ink check. The resize handle came out as role group in our inspect tree (AccessKit calls it splitter): mapped to separator in inspect.rs; rerunning.
- 2026-12-18T10:46Z Clean commits on kit/t191: 48b8956b (pressed header hides its separators), 64d3e769 (resizable columns), 75bd199d (Files secondary columns; unmarked, starts the workflow). Scratch branches kit/t191-wip and kit/t191-c2 hold work in progress only (to delete after landing). Prototypes part on the WIP: 0 failures, Files ink check passes light and dark, rest and selected. Pictures read back from the remote machine at scale 2.
- 2026-12-18T11:07Z First workflow run 50279086343 failed: the tables part's new checks took the components stage (main, menus, desktop, tables under one 300 s limit) past its limit (exit 124), and the canvas entry was taller than its stage. Fix 4315f6ea: the header and resize checks move to their own part, table-columns, in the second shard (about 30 s); the canvas entry 720x580. Remote: tables and table-columns pass, shards partition check passes. Pushed; new workflow run.
