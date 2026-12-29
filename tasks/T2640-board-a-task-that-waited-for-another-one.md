---
id: T2640
title: Board: a task that waited for another one is told when that one is done
status: queued
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T18:21Z
---

## Goal

When a task is closed, whoever waits for it hears of it the same minute.

Found on 2026-12-29: the last step for X11 apps waited for a task that had been closed for days, and nobody took it up again. Five more tasks named a reason to wait that was gone.

- When a task is done, the board's listener says which open tasks name it in what blocks them.
- tools/task status lists the open tasks whose every named reason is done.
- A task that names no other task is left alone: only ids are read, no words are guessed.
