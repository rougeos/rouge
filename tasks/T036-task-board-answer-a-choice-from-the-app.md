---
id: T036
title: Task board: answer a choice from the app
status: in-progress
owner: task board agent
area: kit
created: 2026-12-16
updated: 2026-12-17T00:45Z
parent: T010
---

## Goal

The next step for the app once it is running (the owner, 2026-12-16: "Yes that will be the next step for the app, but let's get it running first."). For a task that waits on the owner, the owner picks an option or writes an answer in the app; the app writes it to the task's file (through the same rules as `tools/task`), so the orchestrator sees it and acts on it. The first version of the app only reads.

## Done when

- [ ] A format for a choice's options and its answer in the task file, added to spec 14.
- [x] The owner can answer from the details pane; the answer is in the file at once.
- [ ] Checked by the orchestrator and on `main`.

## Log

- 2026-12-17T00:29Z started
- 2026-12-17T00:29Z plan: the Choice and Answer sections, tools/task choose and answer with tests (one commit), then the details pane (second commit)
- 2026-12-17T00:32Z tool commit a51a413: choose and answer, validate checks Choice and Answer; 16 tool tests pass (macOS Python and the VM); the real board validates unchanged
- 2026-12-17T00:45Z app commit a6d3c88 (on main 62b293b..a4897bd): the choice form in the details; typecheck, 24 unit tests, behaviour checks (choice: answer by option and in writing, every frame consistent) and snapshots of 4 canvas entries pass; ready for the orchestrator's check
- 2026-12-17T00:45Z checked: The owner can answer from the details pane; the answer is in the file at once.
