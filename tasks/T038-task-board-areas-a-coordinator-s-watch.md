---
id: T038
title: Task board: areas, a coordinator's watch, questions for the owner
status: done
owner: task board agent
area: kit
created: 2026-12-17
updated: 2026-12-17T01:28Z
parent: T010
---

## Goal

The tool's half of the owner's vision (D78, spec 14 "Areas, coordinators and the inbox"):
- the list of areas in tasks/areas.md, an area checked against it,
- owner unassigned and tools/task assign,
- the waiting field,
- tools/task ask (a question with or without options) and answer for both,
- and tools/task watch --area for a coordinator's session.

## Done when

- [x] tasks/areas.md with os, kit and apps; new and validate refuse an area that is not listed (existing files still read).
- [x] assign, ask, answer and the waiting field, with tests; choose kept as ask with options.
- [x] watch --area prints a task once when it needs the coordinator, at start and as files change, with a test.
- [x] Checked by the coordinator and on main; the existing tasks migrated.

## Log

- 2026-12-17T00:59Z started
- 2026-12-17T01:05Z commit fda27a9: areas.md, assign, waiting field, ask/answer for choices and open questions, watch --area, list --waiting, done --by coordinator; 19 tool tests pass on macOS and the VM;
  - the real board validates
- 2026-12-17T01:10Z second commit bfc71d3: ask again once the last question is answered; asked: carries the options; 19 tool tests pass (macOS and VM)
- 2026-12-17T01:22Z checked: tasks/areas.md with os, kit and apps; new and validate refuse an area that is not listed (existing files still read).
- 2026-12-17T01:22Z checked: assign, ask, answer and the waiting field, with tests; choose kept as ask with options.
- 2026-12-17T01:22Z checked: watch --area prints a task once when it needs the coordinator, at start and as files change, with a test.
- 2026-12-17T01:22Z fda27a9 and the app's first commit (3e0f001) checked by the coordinator (19 tool tests on the Mac; the app's 54 behaviour checks on Linux with the new tool) and on main;
  - tasks/areas.md added and the board migrated; the app reopened on the owner's Mac and shows the 11 waiting tasks with their forms.
  - Still to come: ask again after an answer
- 2026-12-17T01:28Z checked: tasks/areas.md with os, kit and apps; new and validate refuse an area that is not listed (existing files still read).
- 2026-12-17T01:28Z checked: assign, ask, answer and the waiting field, with tests; choose kept as ask with options.
- 2026-12-17T01:28Z checked: watch --area prints a task once when it needs the coordinator, at start and as files change, with a test.
- 2026-12-17T01:28Z checked: Checked by the coordinator and on main; the existing tasks migrated.
- 2026-12-17T01:28Z done

## Result

tools/task has areas (tasks/areas.md), assign, ask (a choice or an open question, again after an answer), answer, the waiting field, watch --area and list --waiting.

On main as fda27a9 and bfc71d3; the board migrated to os, kit, apps; 19 tool tests.
