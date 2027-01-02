---
id: T3181
title: IconGrid and Table: drag-to-select multiple items (marquee in IconGrid, Finder-style without rect in Table)
status: done
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T07:13Z
---

## Goal

Add multi-item drag-selection support to IconGrid and Table in @rouge-kit/components for Files (and any multi-select grid/table).

The owner, 2027-01-01: "Needed in Files: select multiple files through drag and select in icon view. Also in list view, but without the rect (like finder)."

Behavior (classic macOS Finder / D63):
1. IconGrid (icon view, with marquee rectangle):
   - Pressing and dragging from empty space (gutter/margins/background, not an item's icon or label) draws a crisp translucent marquee selection rectangle (matching kit/design/tokens.md) and live-selects every item intersecting the rectangle.
   - Pressing and dragging on an item still initiates an item/multi-selection drag as today (T2888), never a marquee.
   - Supports auto-scrolling smoothly when dragging past the top or bottom edge of the scroll viewport.
   - Respects Cmd/Shift modifiers (extending/toggling against the prior selection).

2. Table (list view, Finder-style WITHOUT a rectangle):
   - Pressing and dragging from empty space (below the rows or blank whitespace outside row icon/name drag hit area, matching macOS Finder list view) sweeps across rows and live-selects them continuously WITHOUT drawing any selection rectangle.
   - Pressing and dragging on a row's icon/name/selected drag target still starts a row/file drag as today (T2888).
   - Supports auto-scrolling smoothly when dragging past the top or bottom edge, and Cmd/Shift modifier behavior.

3. Scoped to multi-select controls only; does not break single-select tables, inline rename, column resizing, or drag-out.

## Done when

- [x] IconGrid draws a marquee rectangle when dragging from empty space and live-selects intersecting items (with auto-scroll and modifier support) while preserving item drag-out
- [x] Table supports Finder-style drag-selection from empty space without drawing a rectangle (with auto-scroll and modifier support) while preserving row drag-out and column resize
- [x] Automated interaction and visual checks pass on both x86_64 and aarch64 and kit/docs/changes/ entry added for Apps

## Log

- 2027-01-02T01:42Z Queued by Kit as the first piece of library work after Desktop 97, for 98. It starts on 97's branch, which has dragging files out of Files (T3143) and the selection that it must keep.
  - IconGrid first, then Table; Apps can build on each as it is ready
  - To settle in the work: where a press in a row's empty part counts as empty space, as in the Finder's list
- 2027-01-02T01:43Z What Files needs, from Apps; agreed by Kit:
  - In a list, the icon and the name drag the file; the rest of the row sweeps. A selected row drags from anywhere. A full folder has no empty space below its rows
  - A row that offers nothing (in the Trash, a link) is swept from anywhere
  - While the pointer moves each change is drawn, and the app is told which one is the last, so that it saves once. Escape gives back the selection from before
  - A sweep with the edge scrolling is measured at 10,000 rows
  - Nothing of it where one item alone can be chosen
- 2027-01-02T04:15Z started
- 2027-01-02T04:15Z Started by t3181-drag-select. IconGrid's rectangle first: the press is followed with the element's track event, which needs Shift and Command added to it; the list is scrolled from JavaScript while the pointer is held at an edge.
- 2027-01-02T04:40Z IconGrid and Table are both on kit/t3181-drag-select (38fe32a9d5); behaviour checks running in hosted jobs on both processors, not yet passed.
  - For Apps (T3182): onSelectionChange(keys, isFinal) - isFinal is false while a sweep goes on, true once at its end; the grid sweeps from the empty ground when selectionMode is multiple. Entry: kit/docs/changes/2027-01-02-T3181.md.
- 2027-01-02T05:20Z IconGrid's sweep is ready for Apps (T3182): its checks pass on arm64 and x86_64 (hosted jobs, kit/t3181-drag-select at 765247f065), including 10,000 items with edge scrolling.
  - Use onSelectionChange(keys, isFinal) and selectionMode multiple. Table is still being verified.
- 2027-01-02T06:14Z Table is ready on kit/t3181-drag-select: drag to select with no rectangle, the icon and name drag the file, checks pass on arm64 and x86_64 in hosted jobs.
  - 10,000 rows under edge scrolling: one change a row, median 48 ms, 95th 50 ms. Icon grid, 10,000 items: one change a line, median 220 ms, 95th 244 ms. Both are the scroll speed of 600 points a second, with no stall.
  - For Apps: in a multi-select Table an unselected row is now dragged by its icon and name only, and a press below the rows clears the selection. No whole workflow run yet.
- 2027-01-02T06:14Z checked: IconGrid draws a marquee rectangle when dragging from empty space and live-selects intersecting items (with auto-scroll and modifier support) while preserving item drag-out
- 2027-01-02T06:14Z checked: Table supports Finder-style drag-selection from empty space without drawing a rectangle (with auto-scroll and modifier support) while preserving row drag-out and column resize
- 2027-01-02T06:15Z Coordinator: read whole at a1a01f5098 and accepted for Desktop 98, but for one question that is being tried: whether a finger on a touch screen still scrolls the list and the icons, or now selects. It merges into 98 without a conflict.
  - Settled: an unselected row is dragged by its icon and name, and a click below the rows clears the selection, as in the Finder
- 2027-01-02T06:15Z Touch screen: no finger can be tried, and none scrolls today, on main or on this branch. Our compositor offers apps no touch input (only keyboard and pointer), drops what a touch screen reports and has no touch test input; its README lists a touch screen as not done. Read from the code, nothing run. Nothing changed (a1a01f5098).
  - For whoever adds touch: read from the renderer's code, a finger on an element that listens for a drag drags it instead of panning. So a sweep must then be kept to a mouse or touchpad press, in IconGrid's and Table's empty ground and rows, with a check.
- 2027-01-02T06:15Z Coordinator: joined into kit/joint-98 (b596d23cd5) for Desktop 98. Our compositor has no touch screens yet, so nothing is lost today; what a finger has to do is written in T3193. Left: 98's whole run.
- 2027-01-02T07:13Z checked: Automated interaction and visual checks pass on both x86_64 and aarch64 and kit/docs/changes/ entry added for Apps
- 2027-01-02T07:13Z done

## Result

On main with Desktop 98 (3674a48aae). Several items are selected by dragging in the icon grid, with a rectangle, and in a table, without one. Its checks passed on both processors in the whole run. A finger on a touch screen is T3193.
