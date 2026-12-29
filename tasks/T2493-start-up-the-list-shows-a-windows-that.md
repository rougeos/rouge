---
id: T2493
title: Start-up: the list shows a Windows that is on another disk
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T12:21Z
parent: T2351
---

## Goal

The list at the start shows a Windows on another disk of the computer too, and starts it.

D463 says so. Our boot loader finds a Windows by itself only on the partition that it was started from, so a Windows on another disk needs a way of its own, by the computer's own list of what it can start.

Until then the installer says that such a Windows is started from the computer's own menu.

## Done when

- [ ] The list shows a Windows on another disk, and it starts from there
- [ ] A disk that is not attached leaves no dead row in the list

## Log

- 2026-12-29T12:21Z started
