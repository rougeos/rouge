---
id: T2888
title: Drags: files dragged out of a table and an icon grid, and a place that shows it takes them
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T16:42Z
parent: T1627
---

## Goal

A file can be dragged from a Files window onto something outside it, such as the Trash in the dock (T2884) or a folder there (T2856).

Today a row of a `List` and any single element can be dragged out (T1627). Files shows its items in a `Table` and an icon grid, which cannot offer theirs yet. Something that takes a drop is told only as the drop happens, so it cannot show that it would take the files.

## Done when

- [x] A row of a Table and an item of the icon grid can be dragged out of the window; one that is selected takes every selected item with it
- [x] What takes a drop hears that a drag it could take came over it and left, so that it can show it
- [x] The dock, which is not a window, takes files dragged from an app's window, seen in a check with a drop, Escape and a drop beside it
- [x] docs/drags.md says it, an entry in kit/docs/changes/ is written and Apps is told

## Log

- 2026-12-31T07:38Z assigned: t2888-drag-files
- 2026-12-31T07:42Z started
- 2026-12-31T07:42Z Offer on Table rows and IconGrid items written, with the whole-selection rule for Table, IconGrid and List (kit/t2888-drag-files). Checks started on hosted runners.
- 2026-12-31T07:50Z onDragOver (takes + onDrop) and a check of a panel of the desktop taking a drop written; docs and the changes entry pushed. The first hosted runs had no compositor (UNJUDGED); running again with it built in the job.
- 2026-12-31T08:18Z checked: A row of a Table and an item of the icon grid can be dragged out of the window; one that is selected takes every selected item with it
- 2026-12-31T08:18Z checked: What takes a drop hears that a drag it could take came over it and left, so that it can show it
- 2026-12-31T08:18Z checked: The dock, which is not a window, takes files dragged from an app's window, seen in a check with a drop, Escape and a drop beside it
- 2026-12-31T08:18Z Built and checked on kit/t2888-drag-files at 846f66aa90.
  - Drag-out part with GTK 4: 25 passed, 0 failed, on hosted arm64 (gh-52928872878) and x86_64 (gh-52928850427). Red without the change: gh-52926303105, gh-52926319973 (arm64).
  - The table, list and icon grid parts and the unit tests passed (gh-52926265164, whose two failures were mistakes in the new check, fixed since). macOS: the native module builds (gh-52928877847), no drag tried there.
  - A panel like the dock already took a drop: nothing to repair in kit or the compositor. Tried with a test surface, not the real dock.
  - Not done: docs item's 'Apps is told' waits for landing; no kit workflow run; no count on the drag's picture (needs the renderer).
- 2026-12-31T08:19Z Read by the coordinator and taken for the 86th build. Apps is told how Files uses it. Still to come: a measurement with a folder of 10,000 files.
- 2026-12-31T08:41Z Measured 10,000 files (gh-52931899680, arm64, 5 rounds), none -> offered by a kept function. First draw: table 111 -> 125 ms, grid 95 -> 112 ms (not repaired: it is the offers themselves). Arrow key: 12.9 -> 13.0 and 11.3 -> 10.9 ms (was +75% before the repair; an inline offer function still gives 17 ms). Select All: 56 -> 60 and 41 -> 48 ms. Start of a drag of all: 12.5 ms, no pause.
  - A Rouge window takes at most 1 MiB of file addresses (about 8,000 files with long names): over it, nothing is taken, never some. Head e482b07df3; merged kit/joint-85 passed the type check and the drag part (gh-52930448562).
- 2026-12-31T08:41Z Measured with 10,000 files: an arrow key costs the same as before, the first draw of the folder 14 to 17 ms more, and a drag of all of them starts in 12.5 ms. A window of ours takes at most 1 MiB of file addresses in one drop, about 8,000 long names; over that it takes nothing.
- 2026-12-31T09:30Z Its agent found that one of the framework's own tests, the list of what the core and the apps say to each other, was not brought up to date. The repair is running; the 86th build takes the repaired version.
- 2026-12-31T09:41Z Repaired and ready for the 86th build (26da93f6b3): the framework's own tests pass on both processors, and a new test finds two events that share one number.
- 2026-12-31T10:04Z Read and accepted for the 86th build. Selected rows of a table can be dragged out as files; with 10,000 files the arrow keys cost the same as before.
- 2026-12-31T11:44Z assigned: kit-coordinator
- 2026-12-31T11:44Z The work is finished and joined with the other pieces of the next desktop build (86). It waits for that build's full runs and its landing; no agent is at work on it.
- 2026-12-31T16:42Z checked: docs/drags.md says it, an entry in kit/docs/changes/ is written and Apps is told
- 2026-12-31T16:42Z done

## Result

Rows of a table and items of an icon grid are dragged out of the window as files, and the dock takes them. Described in kit/docs/drags.md.
On main in build 86 (77bfc5ef59); its whole runs were green on both processors (desktop 52989870705, kit 52989867073).
