---
id: T1670
title: Table — Open a context menu for the row under the pointer
status: in-progress
owner: t642-table-pictures
area: kit
created: 2026-12-26
updated: 2026-12-26T14:11Z
parent: T771
---

## Goal

Files needs app actions on the row where a person opens the context menu. Select Notes and secondary-click Music. Move to Trash must target Music or be unavailable there, even if the previous selection was Notes.

Table supplies selection and open callbacks. A ContextMenu around the whole table has no row key. Guessing from window coordinates also risks treating the heading or a blank area as a row after scrolling.

## Done when

- [ ] A secondary click on a row identifies it by key for the menu. Opening over the header or blank space cannot offer the previous row’s actions. Check after scrolling and reordering.
- [ ] Document how the menu relates to selection and keyboard invocation. If a row disappears before the action, the same position cannot silently target another row.

## Log

- 2026-12-26T13:44Z assigned: t642-table-pictures
- 2026-12-26T13:51Z started
- 2026-12-26T13:53Z Read first: nothing in the library knows which row a secondary press is on. The context menu hears the press for all it surrounds, with a point and no row, and the menu key reaches no app.
  - The form is proposed to both coordinators: Table gets no prop; the context menu around it can be asked for its entries by rows, and gives the same rows to the action.
  - Rows are keys: the pressed row alone, or every selected row when it is one of them, or none over the header and below the rows. The selection does not change.
  - It needs a little Rust, so that a row's record can answer a secondary press as it answers a press. Asked before writing it.
- 2026-12-26T13:53Z blocked: the coordinators' word on the form and on the Rust it needs
- 2026-12-26T13:56Z unblocked
- 2026-12-26T13:58Z started
- 2026-12-26T13:58Z The form is accepted by both coordinators, with the Rust it needs. Work begins on kit/t1670-row-menu, cut from kit/t1671-table-heading.
- 2026-12-26T14:11Z Written on kit/t1670-row-menu (0cb8aad5e): ContextMenu and CommandContextMenu take a function of the rows' keys, the table says which rows, the secondary press of a template row carries its record and its point, the menu key and Shift F10 have a name. 512 plain tests and the types pass; the canvas entry is drawn light and dark. A hosted job compiles it and runs the new behavior part.
