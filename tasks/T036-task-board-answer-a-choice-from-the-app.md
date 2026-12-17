---
id: T036
title: Task board: answer a choice from the app
status: queued
owner: task board agent
area: kit
created: 2026-12-16
updated: 2026-12-16T23:39Z
parent: T010
---

## Goal

The next step for the app once it is running (the owner, 2026-12-16: "Yes that will be the next step for the app, but let's get it running first."). For a task that waits on the owner, the owner picks an option or writes an answer in the app; the app writes it to the task's file (through the same rules as `tools/task`), so the orchestrator sees it and acts on it. The first version of the app only reads.

## Done when

- [ ] A format for a choice's options and its answer in the task file, added to spec 14.
- [ ] The owner can answer from the details pane; the answer is in the file at once.
- [ ] Checked by the orchestrator and on `main`.
