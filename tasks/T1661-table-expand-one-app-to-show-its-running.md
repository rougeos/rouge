---
id: T1661
title: Table — Expand one app to show its running copies
status: in-progress
owner: t1661-expand
area: kit
created: 2026-12-26
updated: 2026-12-27T13:16Z
waiting: the owner
parent: T506
preview: canvas kit/t1661-expand: Table: rows that open
---

## Goal

Task Manager needs an accessible disclosure in the first column of a Table row (D541, T1148). A single row can represent two launches of the same app. A person needs to see that it expands and choose one copy without losing the column alignment, selection or keyboard focus.

For example, a row with two copies expands into two indented rows with their own CPU and memory values. A neighboring app with one copy has no disclosure. Table.onOpen alone leaves the choice undiscoverable. T1151 covers the launch data and the actions.

## Thread

- 2026-12-27T04:36Z agent, iteration 1: Table rows that open: the chevron opens or closes, a press elsewhere on the row selects it, and the rows below are indented.
  - Try the first table (left). The right arrow opens a row, the left arrow closes it or goes to the row above it. The stills to the right show a selected process, two levels, and a table where nothing opens, which has no empty space before its icons.
  - your turn: is the indent (16 pt a level) right? Say yes, or what to change.

## Done when

- [ ] A pointer can expand and collapse a group in Table with a visible disclosure. The children align under the group's first column and the remaining columns line up.
- [ ] Keyboard and assistive technology can identify and change expansion. Collapsing a selected child keeps focus in the table. Cover the two-copy and single-copy example and document the public interface.

## Log

- 2026-12-27T04:04Z The owner confirmed in T506 that double-click was hard to discover. A click on the row selects it. Only the chevron toggles the group with a pointer. Indent the children and keep their numerical columns aligned.
- 2026-12-27T04:08Z assigned: t1661-expand
- 2026-12-27T04:21Z started
- 2026-12-27T04:22Z Plan sent to kit-coordinator: rows that hold rows (childRows) with a controlled expanded list as the sidebar's; asked who lands first in table.tsx.
- 2026-12-27T04:27Z Library part built on kit/t1661-expand (9d415b422): childRows/expanded on Table, chevron, arrows, canvas entry 'Table: rows that open'. A hosted trial and pictures (gh-52056706784) running.
- 2026-12-27T04:30Z Trial and pictures passed on a hosted runner (gh-52056878506, 15 of 15 by click and keys; a trial, not a check). kit/t1661-expand at 5d7c5d3f7. Pictures with kit-coordinator before the owner's round.
- 2026-12-27T04:36Z preview: canvas kit/t1661-expand: Table: rows that open
- 2026-12-27T04:36Z Design round opened on T1661 (iteration 1, preview 'Table: rows that open', kit/t1661-expand 5d7c5d3f7). apps-coordinator told the branch and the interface.
- 2026-12-27T04:44Z Tried on hosted runners (gh-52058124390): range select across levels, type-to-find, rename in a child, a context menu, right to left (direction turned in the job's copy only).
  - Found and repaired at b58ca90df: a row that opens was named 'Collapse Alpha Alpha a' to assistive technology; now its cells only.
  - Open: a disabled row's chevron is disabled with it.
- 2026-12-27T04:49Z A disabled parent row stays open or shut as it is (kit-coordinator); written in the prop's comment. Waiting for the owner's answer in the round.
- 2026-12-27T13:16Z For the merge after the design round (from t642-table-pictures, T1670/T1671): build on kit/t1670-on-41 or the joint tree that has it. Two conflicts: selectable.ts (return commit and keep) and table.tsx.
  - Keep in table.tsx: onContextMenu on RowFrame and on Line; MENU_KEY lines first in onKey; TREE_KEYS with a MENU_KEY form; isOutlined in Rec, the signature and the records' dependencies; useRowMenu gets the order of the rows shown.
