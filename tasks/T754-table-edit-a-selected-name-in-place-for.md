---
id: T754
title: Table — Edit a selected name in place for Files
status: in-progress
owner: t641-rename
area: kit
created: 2026-12-23
updated: 2026-12-23T12:59Z
parent: T634
preview: canvas kit/t754-edit-name: Table: a name edited in its row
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
- 2026-12-23T11:48Z First remote job (20261223-113358-c53c) read.
  - The tables, lists and commands beside the edit are unchanged: 255 checks pass, 0 fail; the components' and the React package's own tests pass (67 and 46).
  - The edit's check passed the 18 steps it reached, three times of three: opening, typing, commit, cancel, a refused Return, a refused press, an accepted press that selects its row, a row added, a sort, a scroll out of view.
  - It then stopped on a mistake of its own before the inactive window and the removed row. Corrected at 3667683f4; job 20261223-114833-668d runs it whole.
- 2026-12-23T12:03Z preview: canvas kit/t754-edit-name: Table: a name edited in its row
- 2026-12-23T12:03Z The edit works on Linux with a real keyboard and pointer: job 20261223-114833-668d at 3667683f4, 24 checks of 24, three times of three.
  - New since the first job: an inactive window commits nothing and the draft goes on when it is active again; a removed row takes its field with it, with nothing committed and the focus on the table.
  - The type check passes there from the slot's real path. The failure in the first job was that job's own path (/src is a link to the slot), not the branch.
  - The preview is named: branch kit/t754-edit-name, entry "Table: a name edited in its row". No iteration is posted yet: the owner already has this field to judge in T634's iteration 5, and the coordinator is asked whether to ask twice.
  - Not tried by anyone yet: the keyboard and the focus on a Mac.
- 2026-12-23T12:05Z The coordinator's answer (a message between agents): one design round, in T634. T754 posts no iteration of its own; the owner's words about the field are copied here from there. Meanwhile: the docs and the picture checks.
- 2026-12-23T12:09Z At 5dc79b830, while the owner looks at T634's iteration 5:
  - Main merged; one conflict in the table's imports, with the draggable columns.
  - A picture check (table-edit.mjs, in the pictures job): the text does not move as the field opens, the field with its ring stays in its row and its column, a refused name shows. It passes on this machine's off-screen pictures at both scales, and fails on each of four faults put in on purpose.
  - A row with a field keeps its own name for assistive technology; before, it took the field's label.
  - lists.md, the components' README and changes.md written.
  - T734's branch would meet this one only in changes.md. It is merged once it is on main.
- 2026-12-23T12:23Z T734 is on main and merged here: one conflict, in changes.md, both notes kept. A plain test more holds that an open edit reads no row again and sends no record but the selected one's (table-records, 5 of 5; the components' plain tests, 73). The queued remote job was stopped for one at the new head.
- 2026-12-23T12:59Z Remote job 20261223-122316-482c passed at dec65d9c3, with T734 merged in.
  - The name edit 24 of 24, twice; the four table parts beside it 125 PASS, none failed.
  - The pictures of the 13 table entries at scales 1 and 2: 14 checks of the edit and 18 of the icons' ink at each.
  - The plain tests of the components (73) and of the renderer's package (51), and the types.
  - Not run: any hosted run, and the keyboard on a Mac. The design waits for the owner, in T634.
