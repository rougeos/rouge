---
id: T1970
title: Table: arrow keys go on working after a press that is on no row
status: done
owner: t1661-expand
area: kit
created: 2026-12-27
updated: 2026-12-27T06:18Z
parent: T1960
---

## Goal

After a press on a part of a table that is no row (a column's header, the room under the last row, a group's heading), the arrow keys do nothing until a row is pressed again. The accessibility tree still says that the table has the focus.

Seen on main's own table with a flat list, in a headless session on a hosted machine (gh-52064414010), while T1960 was tried. Not seen on a real screen yet.

As on a Mac, a press there leaves the selection as it is, or clears it, and the arrows go on working.

## Done when

- [x] The cause is known, in the library, the core or the test's own input, and it is said which
- [x] After a press on a header or under the rows, the arrows move the selection, in Table and in List
- [ ] A check that fails without the repair

## Log

- 2026-12-27T05:57Z started
- 2026-12-27T06:17Z The cause is in the test's own input. Nothing is wrong in the library, the core or the renderer.
  - My probe gave the pointer a point of the window as a point of the screen. The window sits at 730, 280, so the press landed outside it and the app lost the keyboard.
  - On main (0cb542095), pressed where meant (gh-52067375684): under the rows in Table and in List, and on a column header, the selection stays, the list keeps the focus, and Up and Down move.
  - The T1960 trial had the same mistake. Run again with it corrected (gh-52067606497, at 4f98fac7e): typecheck OK, 21 PASS, 0 FAIL, the heading's cases included.
  - The earlier trials that showed dead arrows are withdrawn. No repair, so no check that fails without one.
- 2026-12-27T06:18Z checked: The cause is known, in the library, the core or the test's own input, and it is said which
- 2026-12-27T06:18Z checked: After a press on a header or under the rows, the arrows move the selection, in Table and in List
- 2026-12-27T06:18Z done

## Result

Nothing was wrong. After a press under the rows of a Table or a List, or on a column header, the arrow keys go on moving the selection.

The trial that seemed to show dead arrows had pressed outside the app: it gave a point of the window as a point of the screen. Pressed where meant, on main, the selection stays, the list keeps the focus, and Up and Down move (hosted run 52067375684).

Item 2 was found so on a hosted machine, not on a real screen. Item 3 falls away: there is no repair to guard.
