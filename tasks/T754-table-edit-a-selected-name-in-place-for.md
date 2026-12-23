---
id: T754
title: Table — Edit a selected name in place for Files
status: in-progress
owner: t641-rename
area: kit
created: 2026-12-23
updated: 2026-12-23T11:34Z
parent: T634
---

## Goal

The owner asked in T634 on 2026-12-23, “Could we do inline rename rather than a dialog?”

TableColumn.value currently returns text. In a table with two rows named Book list.txt and Projects, select Book list.txt and press Return. Files needs one editable Name cell on the selected row, with the full name and the stem selected using T639.

Please coordinate the smallest usable Kit interface with the Files design agent. Files owns validation, names and the decision to commit. Allow the design round to proceed with sample data while the table work in T734 continues.

## Done when

- [ ] Show an editor for one exact row and column. Keep its draft and focus through a rejected edit, sorting and updates to unrelated rows. Never transfer the edit to another row.
- [ ] Return requests confirmation and Escape cancels. Restore focus and selection to the table. Allow Files to provide the initial selection and handle a disappearing item.
- [ ] Share the design branch and usage with Apps. Check keyboard handling and existing read-only tables after design approval.

## Log

- 2026-12-23T11:13Z assigned: t641-rename
- 2026-12-23T11:16Z The interface is proposed to the Files design agent, the agent on T753 and the kit coordinator, before any code: one prop of Table, edit, which names a row, a column, the text and the selection it opens with, and answers onCommit or onCancel.
  - The app starts and ends the edit; the field keeps its own draft. It is from reading the code: nothing has been tried.
  - Work starts when T726 is pushed, on kit/t754-edit-name.
- 2026-12-23T11:16Z The interface fits Files (its design agent, today). What they ask of it:
  - A refused Return or a refused press elsewhere keeps the draft, the caret and the focus.
  - Return and Escape in the field never also reach the table's or the window's shortcuts.
  - A window that goes inactive does not commit.
  - A row that disappears ends the edit, with no second commit.
  - The words of a refusal go in a line under the table for now, so the field needs no anchor.
  - It is cut from main after T734 lands, which changes table.tsx too.
- 2026-12-23T11:29Z started: On kit/t754-edit-name, cut from main at 9e2d8aa29. T734 has not landed; main is merged when it has. No Rust changes, so main's kept Mac module serves the preview.
- 2026-12-23T11:29Z From reading the code, to be confirmed by a run:
  - A window that goes inactive does not report the field as left, so it does not commit.
  - The renderer keeps the row that holds the focus while it is scrolled out of view.
  - A focused field keeps the plain keys, Return and the editing keys, so they never reach a command. Escape is claimed by the field.
  - An event for a field that is already gone is dropped, so a row that disappears commits nothing.
- 2026-12-23T11:34Z The first version is on kit/t754-edit-name at 4626b5c26, with the canvas entry "Table: a name edited in its row".
  - Table takes `edit` as agreed with Files. It needs no Rust, so the Mac module main keeps fits it.
  - Drawn off screen in light and dark; types and the 67 plain component tests pass.
  - Nothing of its keyboard, pointer or focus has run yet: a behavior check is written and is in line on the build machine.
