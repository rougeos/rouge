---
id: T038
title: Task board: areas, a coordinator's watch, questions for the owner
status: in-progress
owner: task board agent
area: kit
created: 2026-12-17
updated: 2026-12-17T01:10Z
parent: T010
---

## Goal

The tool's half of the owner's vision (D78, spec 14 "Areas, coordinators and the inbox"): the list of areas in tasks/areas.md, an area checked against it, owner unassigned and tools/task assign, the waiting field, tools/task ask (a question with or without options) and answer for both, and tools/task watch --area for a coordinator's session.

## Done when

- [ ] tasks/areas.md with os, kit and apps; new and validate refuse an area that is not listed (existing files still read).
- [ ] assign, ask, answer and the waiting field, with tests; choose kept as ask with options.
- [ ] watch --area prints a task once when it needs the coordinator, at start and as files change, with a test.
- [ ] Checked by the coordinator and on main; the existing tasks migrated.

## Log

- 2026-12-17T00:59Z started
- 2026-12-17T01:05Z commit fda27a9: areas.md, assign, waiting field, ask/answer for choices and open questions, watch --area, list --waiting, done --by coordinator; 19 tool tests pass on macOS and the VM; the real board validates
- 2026-12-17T01:10Z second commit bfc71d3: ask again once the last question is answered; asked: carries the options; 19 tool tests pass (macOS and VM)
