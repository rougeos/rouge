---
id: T986
title: Board: a task's title, goal and open items can be reworded with the tool
status: done
owner: t642-table-pictures
area: kit
created: 2026-12-23
updated: 2026-12-23T19:36Z
---

## Goal

The task tool cannot change a task's title, its goal or the words of an open item, so a goal that is no longer true stays on the board, or is edited by hand in the file.

Read in T982: nine old kit tasks need a new text.

## Done when

- [x] tools/task reword ID changes the title, the goal or one open item; the old words go into the log, and it refuses to change a ticked item, a closed task or words of the owner's in quotes
- [x] Tests, the text in specs/14-task-board.md, and the other coordinators told
- [x] The nine tasks of T982's table have goals that are true today

## Log

- 2026-12-23T19:13Z started: The tool first, on a branch from main with its tests and the spec's text; then the new texts, after it has landed.
- 2026-12-23T19:19Z The command is written: tools/task reword, for the title, the goal or one open item, on kit/t986-reword (13c2e03d1), with its tests and the text in specs/14-task-board.md.
  - The whole suite of 62 tests passes. After it one line of a new test was corrected and the five new ones ran again.
  - Ten faults put in one at a time are all caught.
  - Tried on a copy of the real board: a cut in the owner's words is refused.
  - It waits for the coordinator to land it. The twelve new texts are written meanwhile.
- 2026-12-23T19:21Z The coordinator read the command whole; it lands with the next joint tree.
  - The new texts are ready: 12 goals, 4 titles and 6 open items, for T100, T107, T109, T111, T122, T160, T171, T200, T222, T279, T281 and T282. Tried on a copy of the board: all accepted, the owner's words unchanged, validate clean.
  - They go in on the coordinator's word, after the landing.
- 2026-12-23T19:21Z blocked: waits for the landing of tools/task reword (kit/t986-reword), then the coordinator's word to put the twelve texts in
- 2026-12-23T19:34Z The command is on main (b7b300fd6), the same as on the branch. The new texts wait for the coordinator's word.
- 2026-12-23T19:36Z unblocked
- 2026-12-23T19:36Z checked: The nine tasks of T982's table have goals that are true today
- 2026-12-23T19:36Z The twelve texts are on the board, written with the command: 12 goals, 3 titles and 7 open items.
  - Each task's old words were compared with its file from before: every line is still there, in the log.
  - T222 stays one task; its goal and its third item say that the password field's name is T984.
- 2026-12-23T19:36Z checked: tools/task reword ID changes the title, the goal or one open item; the old words go into the log, and it refuses to change a ticked item, a closed task or words of the owner's in quotes
- 2026-12-23T19:36Z checked: Tests, the text in specs/14-task-board.md, and the other coordinators told
- 2026-12-23T19:36Z done

## Result

On main in b7b300fd6. The twelve texts are on the board in new words, the old ones kept in each log; the other coordinators know of the command.
