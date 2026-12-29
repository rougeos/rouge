---
id: T1661
title: Table — Expand one app to show its running copies
status: done
owner: t1661-expand
area: kit
created: 2026-12-26
updated: 2026-12-28T14:14Z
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

- [x] A pointer can expand and collapse a group in Table with a visible disclosure. The children align under the group's first column and the remaining columns line up.
- [x] Keyboard and assistive technology can identify and change expansion. Collapsing a selected child keeps focus in the table. Cover the two-copy and single-copy example and document the public interface.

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
- 2026-12-28T09:52Z The owner settled the look (2026-12-28 09:23Z, in T506, which shows this component):
  - "Indentation and chevron are good."
  - "Let's not update the button copy depending on what's selected." (Apps' to carry out.)
  - Next: merge main, take the round's entries and knobs out, checks each seen red, change note, the whole kit run.
- 2026-12-28T10:16Z Merged main (T1670) into kit/t1661-expand (1c017a705); the menu key works in a table whose rows open. Behavior checks in part table-rows, change note written (6aaab37e4).
  - Hosted: typecheck OK, 28 of 28 pass; each of 17 faults put back was seen red (gh-52270677242, and gh-52273361260 for the right-to-left one, whose first try had no catalog and failed on good code).
  - Next: the whole kit run.
- 2026-12-28T10:17Z Whole kit run started: 52274056911 on 665ab51251 (kit/t1661-expand, main merged).
- 2026-12-28T10:25Z 77b151268 adds: an assistive client (AT-SPI) opens and closes a row by its chevron. Hosted: passes (gh-52274179533), seen red with the row never opening and never closing (gh-52274858352). The whole kit run on 77b151268 is running.
- 2026-12-28T10:46Z Run 52274165806 (77b151268) failed on one thing, read in its whole log: table-heading on the four tables where rows open, the chevron standing between the heading and the icon (the approved look).
  - 8bd028c40 teaches the check that. On that run's pictures 132 pass, 0 fail. Faults put back, both seen red (gh-52278468276): the chevron's place 4 pt wider, the top rows indented as children.
  - Whole kit run with x86_64 started on 8bd028c40.
- 2026-12-28T11:07Z Run 52278769931 (8bd028c40, with x86_64 asked): all green but pictures. The earlier failure had hidden it: the snapshot script stops at its first red check. The chevron, a 20 by 24 pt button, was measured as a text label, so only the middle of its shape was read.
  - Fixed in the check (measured as an icon button, centred on both axes); checks.mjs passes on that run's pictures at both scales. A hosted job now runs the whole snapshot script, so that nothing further is hidden, and the fault seen red, before the next whole run.
- 2026-12-28T11:18Z Whole snapshot script on 75afd1cbf: passes, cap-centring too; a chevron put 2 pt low is seen red (gh-52282137215). Whole kit run with x86_64 started on 75afd1cbf.
- 2026-12-28T11:56Z Green: run 52283865639 on 75afd1cbf1 (arm64 and x86_64, every job; macOS not run, no Rust changed). Merges into main cleanly. Handed to kit-coordinator.
- 2026-12-28T11:56Z checked: A pointer can expand and collapse a group in Table with a visible disclosure. The children align under the group's first column and the remaining columns line up.
- 2026-12-28T11:56Z checked: Keyboard and assistive technology can identify and change expansion. Collapsing a selected child keeps focus in the table. Cover the two-copy and single-copy example and document the public interface.
- 2026-12-28T12:12Z Accepted by kit-coordinator at 75afd1cbf1, goes with the 57th. To do at the next merge of main, not before the landing: a check that focus stays in the table when the chevron closes over a selected child.
- 2026-12-28T12:46Z Handoff: kit/t1661-expand at 75afd1cbf1, accepted, not on main yet. Left: the focus-on-close check at the next merge of main.
- 2026-12-28T13:05Z On main with the 57th build (f2a40ee49). Apps is told.
  - Left before this closes: a check that focus stays in the table when the chevron closes over a selected child.
- 2026-12-28T13:20Z started
- 2026-12-28T13:22Z Focus-on-close check written on kit/t1661-focus (74c1badc0), hosted job gh-52303846285. The waiting state can't be cleared by tools/task here: only the owner's thread message, an answered Choice, or done removes it, and none of the first two is mine to make. Marking it done clears it.
- 2026-12-28T13:33Z Focus on close, checked in part table-rows (kit/t1661-focus 74c1badc0, test only; table.tsx unchanged).
  - It works today: the chevron closing over a selected child leaves the keyboard in the table, the closed row takes the selection, and the arrows go on from it.
  - Hosted gh-52304777210: clean round 0 failed before and after. A chevron that takes the focus: 2 failed (the two keeps-the-keyboard checks). No heir for the selection: 4 failed, both arrow checks among them.
  - A third fault, the table remounted on close, was not caught: the check stayed green.
  - Mac: developer forum reports say NSOutlineView drops the hidden child from the selection and do not say the parent takes it; not tried on a Mac. Ours keeps the approved, documented behavior.
  - Left: kit-coordinator lands it.
- 2026-12-28T14:14Z done

## Result

On main in the 60th build (af7bce033): with the check that a row closed by its chevron leaves the keyboard in the table.
