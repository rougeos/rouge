---
id: T191
title: Table: a pressed header hides its separators, resizable columns, lighter secondary columns in Files
status: done
owner: table agent
area: kit
created: 2026-12-18
updated: 2026-12-18T12:14Z
---

## Goal

The owner, 2026-12-18: "Table feedback: 1. Pressed header should hide separators. 2. Columns should have an option to be resizable (parent app is responsible for storing values). 3. In Files apps, the columns other than icon and name should be slightly lighter color."

## Done when

- [x] A pressed column header hides the separators on both of its sides for as long as it is pressed, as joined buttons do for a pressed member; nothing changes on hover; a check holds it
- [x] A table's columns can be made resizable: a column is dragged by its header's trailing separator, with a minimum and an optional maximum width;
  - the widths are given by the app and every change is reported to it (the table stores nothing between runs); the resize cursor; keyboard and accessibility for it proposed;
  - a canvas entry and checks (a drag changes the width by the drag's distance, the minimum holds, the other columns keep their widths, 10,000 rows stay smooth)
- [x] In the Files window, the columns other than the icon and the name are drawn in a slightly lighter ink than the name, in rows at rest and in a selected row in a way that still reads, light and dark;
  - the ink is one of our tokens, named in the report
- [ ] The workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T10:19Z started
- 2026-12-18T10:27Z Item 1: header separators moved between the header cells and given adjacent-active: (the joined buttons' mechanism, reused as is; no backend change for it).
  - Today a sortable header fills on press and sorts on release; one that does not sort takes no press: both kept. Pixel check in the tables part (four-column table r, light and dark).
  - Item 2 will add a small protocol op (sv: set a shared value from the interface) and a cursor prop on elements; group_press.rs is not touched.
- 2026-12-18T10:32Z Item 2 built on scratch branch kit/t191-wip (clean commits go to kit/t191 at the end): columns take isResizable, minWidth, maxWidth; the table takes onColumnResize(column, width).
  - Rows follow through bind (w) to a shared value per column that the table sets with a new protocol op, sv (native.setValue), so no row is rendered again; elements take a cursor prop (col-resize).
  - Item 3 drafted: column tone secondary, Files sets it on Date Modified, Size, Kind.
- 2026-12-18T10:40Z Remote checks on the WIP: header press 12/12 pass (light, dark); resize drag/min/max/remount/no-sort/same-frame checks pass;
  - a drag over 10,000 rows: 22 frames, update+encode p50 3.1 ms, p95 5.4 ms, max 6.5 ms (software painter, remote machine); prototypes part 0 failures before the new Files ink check.
  - The resize handle came out as role group in our inspect tree (AccessKit calls it splitter): mapped to separator in inspect.rs; rerunning.
- 2026-12-18T10:46Z Clean commits on kit/t191: 48b8956b (pressed header hides its separators), 64d3e769 (resizable columns), 75bd199d (Files secondary columns; unmarked, starts the workflow).
  - Scratch branches kit/t191-wip and kit/t191-c2 hold work in progress only (to delete after landing). Prototypes part on the WIP: 0 failures, Files ink check passes light and dark, rest and selected.
  - Pictures read back from the remote machine at scale 2.
- 2026-12-18T11:07Z First workflow run 50279086343 failed: the tables part's new checks took the components stage (main, menus, desktop, tables under one 300 s limit) past its limit (exit 124), and the canvas entry was taller than its stage.
  - Fix 4315f6ea: the header and resize checks move to their own part, table-columns, in the second shard (about 30 s); the canvas entry 720x580.
  - Remote: tables and table-columns pass, shards partition check passes. Pushed; new workflow run.
- 2026-12-18T11:22Z Workflow run 50282463620 on 4315f6ea passed (arm64: build, unit-pictures, conformance, behaviour shards 1 and 2, macOS compile).
  - Done on my side: four commits on kit/t191 (48b8956b, 64d3e769, 75bd199d, 4315f6ea); 48b8956b alone would put the tables part past its time limit, so land it with 4315f6ea.
  - Scratch branches kit/t191-wip, kit/t191-c2, kit/t191-c4 can be deleted.
  - Not verified: how a drag feels, the cursor on screen (headless pictures carry no cursor), the macOS cursor, VoiceOver on the handle.
- 2026-12-18T11:22Z checked: A pressed column header hides the separators on both of its sides for as long as it is pressed, as joined buttons do for a pressed member; nothing changes on hover; a check holds it
- 2026-12-18T11:22Z checked: A table's columns can be made resizable: a column is dragged by its header's trailing separator, with a minimum and an optional maximum width;
  - the widths are given by the app and every change is reported to it (the table stores nothing between runs); the resize cursor; keyboard and accessibility for it proposed;
  - a canvas entry and checks (a drag changes the width by the drag's distance, the minimum holds, the other columns keep their widths, 10,000 rows stay smooth)
- 2026-12-18T11:22Z checked: In the Files window, the columns other than the icon and the name are drawn in a slightly lighter ink than the name, in rows at rest and in a selected row in a way that still reads, light and dark;
  - the ink is one of our tokens, named in the report
- 2026-12-18T11:25Z Merged origin/main into kit/t191 (f4fcae97): Props keeps main's moves_window and window_controls and the cursor; the resizable-columns entry is now a framed table like its neighbours.
  - What the canvas's forced press would need to hide the separators:
  - the canvas's state op sets review overrides (kit_core::overrides), which change the pressed header's own style, but the adjacent-active registration in backend-rune view.rs reads each neighbouring group's press from its props' force list (props.forced().press), which the overrides never touch.
  - Either view.rs reads the neighbour's forced press through the overrides as well (h.overrides, the same lookup effective_style makes, a few lines and no change to group_press.rs), or the canvas sets the force prop instead of an override.
  - The first is the smaller and keeps the canvas as it is; a live press already hides them.
- 2026-12-18T11:42Z Merged branch checked: remote run of typecheck, kit-core tests, behaviour parts tables, table-columns and prototypes (216 PASS, 0 failed; resize frame times over 10,000 rows p50 2.65 ms, p95 5.44 ms, max 5.91 ms) and conformance scroll-bar (scroll-bar.corner.table-long-list passes): all pass.
  - Canvas shots of the framed resizable entry at scale 2, light and dark: header and its separators inside the frame, corners clean. Workflow run 50285281311 on f4fcae97 with x86_64 and macOS: passed;
  - every arm64 job and macOS succeed; on x86_64 everything succeeds but conformance, whose one failure is canvas.switch on the examples' LongLists entry (6.1 frames to switch), which T191 does not touch.
  - Scratch branches kit/t191-wip, kit/t191-c2 and kit/t191-c4 deleted. Ready for the coordinator to land.
- 2026-12-18T11:44Z Landed on main as 7e901b81 (run 50285281311 read on the merged branch: arm64 and the macOS job green; x86_64 green but conformance's canvas.switch, the late switch of T190).
  - The Mac module rebuilt (59 s), the canvas reopened: healthy, 159 entries.
  - On the Mac's renderer at scale 2: the Files window in dark, Date Modified, Size and Kind a step dimmer than the names; the entry Table: resizable columns in light, the widths stated under the table.
  - Not seen there: a press on a header and a drag (no input is sent on the owner's Mac); the agent's pictures of both were read.
  - Not built, for the owner to ask for: double click to fit a column (needs text measuring on the script side), resizing from the keyboard.
  - The canvas's forced press does not hide the separators (a few lines in the backend's view.rs, in the task's log).
- 2026-12-18T12:14Z done

## Result

Landed as 7e901b81: a pressed header hides its separators, columns can be resized with the app holding the widths, Files' other columns are in the secondary ink.

Main's run 50288226662 on that commit read by the coordinator: all 12 jobs green, both architectures and the macOS compile.

Looked at on the Mac's renderer: the Files window and the entry Table: resizable columns.

For the owner to judge: the drag's feel and the cursor. Not built: double click to fit, resizing from the keyboard.
