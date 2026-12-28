---
id: T2314
title: Several people: a desktop behind costs nothing
status: queued
owner: kit coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T06:49Z
parent: T1939
---

## Goal

Piece 2 of [several-people.md](desktop/compositor/docs/proposals/several-people.md), section 13 and section 6.

When somebody else is in front, the desktop behind draws nothing. Its apps are told that nobody sees them, and get one word a second, as windows on another desktop do (T629). The desktop's own program is told too, and the computer counts it as nobody being there, at once.

## Done when

- [ ] Ten test apps behind: no picture, at most one wake-up a second, and none once all have stopped asking; a program with one thread goes on; each seen red once
- [ ] On main, and the base's coordinator told
