---
id: T2347
title: Desktop: the launcher and the side column close on the screen they were opened on
status: queued
owner: none
area: kit
created: 2026-12-28
updated: 2026-12-28T09:53Z
parent: T2208
---

## Goal

When another screen becomes the main one while the launcher or the side column is open, closing it can leave its surface behind on the first screen.

Both are taken away from the main screen as it is at that moment, not from the one they were put on (`launcher_shut`, and the column's side in `edge.rs`). Found by reading, while the row of apps was built (T2208), which does it right.

It takes two screens and a change of the main one, so it is rare.

## Done when

- [ ] A step of the compositor's check changes the main screen while the launcher and the side column are open, then closes them, and is red on main
- [ ] Both are taken from the screen they were put on, wherever the main screen is by then
