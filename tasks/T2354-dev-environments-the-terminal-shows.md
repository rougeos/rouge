---
id: T2354
title: Dev environments: the Terminal shows every one, and its sessions keep running
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T18:27Z
parent: T826
---

## Goal

Our Terminal opens shells in any environment, and closing a window leaves the session running.

It waits for the environments, and for the answer whether we build zmx, which needs the Zig compiler.

## Done when

- [ ] Start, detach, attach again from a second window, and end a session
- [ ] What comes back matches what was on the screen, history included
- [ ] A window hears the size in force, where the repeated text ends, and that a session ended

## Log

- 2026-12-29T18:23Z started
- 2026-12-29T18:23Z Started the third piece of the environments' service: sessions that go on when the window closes. Plan written first.
- 2026-12-29T18:27Z The holder of a session is written and its 18 tests pass on a Linux machine: replay of the screen and history, two windows and sizes, endless output, a window that stops reading, ending.
