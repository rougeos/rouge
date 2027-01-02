---
id: T3181
title: IconGrid and Table: drag-to-select multiple items (marquee in IconGrid, Finder-style without rect in Table)
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T04:40Z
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

- [ ] IconGrid draws a marquee rectangle when dragging from empty space and live-selects intersecting items (with auto-scroll and modifier support) while preserving item drag-out
- [ ] Table supports Finder-style drag-selection from empty space without drawing a rectangle (with auto-scroll and modifier support) while preserving row drag-out and column resize
- [ ] Automated interaction and visual checks pass on both x86_64 and aarch64 and kit/docs/changes/ entry added for Apps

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
