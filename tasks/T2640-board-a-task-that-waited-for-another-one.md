---
id: T2640
title: Board: a task that waited for another one is told when that one is done
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T18:52Z
---

## Goal

When a task is closed, whoever waits for it hears of it the same minute.

Found on 2026-12-29: the last step for X11 apps waited for a task that had been closed for days, and nobody took it up again. Five more tasks named a reason to wait that was gone.

- When a task is done, the board's listener says which open tasks name it in what blocks them.
- tools/task status lists the open tasks whose every named reason is done.
- A task that names no other task is left alone: only ids are read, no words are guessed.

## Log

- 2026-12-29T18:47Z On base/waits-told: the listener reports a waited-for task that is done, and status lists tasks whose named reasons are all done.
  - 78 tests of the tool and check-sources pass; listener speed unchanged on 2,643 files. Waits for the coordinator's reading.
- 2026-12-29T18:52Z On main. A listener says when a task that another one waited for is closed, and tools/task status lists the open tasks whose reason to wait is gone.
- 2026-12-29T18:52Z done
