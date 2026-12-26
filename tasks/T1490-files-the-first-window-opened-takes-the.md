---
id: T1490
title: Files: the first window opened takes the place of the one closed last
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-26T13:39Z
parent: T423
---

## Goal

Found by the OS side in the code, 2026-12-24, not seen on a screen yet: a Files window that is closed loses its row, and the next start gives its window a new random id. The desktop knows a window by that id, so it places the new one as new.

What is meant: the first window that Files opens while it has none takes the id of the one that was closed last. The desktop then puts it where that one was. Its folder is not part of this.

A second window beside it gets an id of its own, as today.

Waits for the owner's answer on T423, question 1. The framework needs no change: it takes the id it is given at the window's first render.

## Done when

- [ ] Files is closed with its last window and opened again: the window is where it was, with the size it had
- [ ] With two windows closed one after the other, the first new one takes the place of the last closed; the next is placed as new
- [ ] After a restart with windows open, each still comes back at its own place

## Log

- 2026-12-24T18:47Z blocked: the owner's answer on T423
- 2026-12-25T01:26Z Seen on the test PC (lab image of ab7a8fe60), a Files window at Downloads, moved, then a restart of the computer: Files opens at Home and at the place of a new window.
  - Its row is in windows.sqlite with the right folder; nobody asks for it. That comes with step 3 of T426, which is not on main yet, so item 3 here is not true today.
  - Until then every restart leaves one more row: 41 on that computer, all but one at Home. Rows that nobody will ask for again need an end, also after step 3.
- 2026-12-26T09:51Z unblocked
- 2026-12-26T09:51Z The owner said yes on T423: always back where it was (D245). Nothing of the framework is missing for this; "Give the id from the window's first render on" in kit/docs/app-structure.md says how.
- 2026-12-26T13:39Z D245 settled the placement rule. Files should keep the last closed window’s position without reopening its old folder. Checking the database and first window identity against T426 before the next implementation.
