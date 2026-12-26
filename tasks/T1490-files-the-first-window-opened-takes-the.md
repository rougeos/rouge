---
id: T1490
title: Files: the first window opened takes the place of the one closed last
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T18:47Z
blocked: the owner's answer on T423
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
