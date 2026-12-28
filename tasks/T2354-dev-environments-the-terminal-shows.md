---
id: T2354
title: Dev environments: the Terminal shows every one, and its sessions keep running
status: queued
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T10:04Z
parent: T826
---

## Goal

Our Terminal opens shells in any environment, and closing a window leaves the session running.

It waits for the environments, and for the answer whether we build zmx, which needs the Zig compiler.

## Done when

- [ ] Start, detach, attach again from a second window, and end a session
- [ ] What comes back matches what was on the screen, history included
- [ ] A window hears the size in force, where the repeated text ends, and that a session ended
