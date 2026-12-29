---
id: T2354
title: Dev environments: the Terminal shows every one, and its sessions keep running
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T19:37Z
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
- 2026-12-29T19:37Z Terminal sessions are built on a branch: they go on when the window closes and come back with their history. Tried with real containers on a Linux machine; not on an image. The Terminal has no way in yet. Two outside readings are still due.
- 2026-12-29T19:37Z Coordinator: the third piece is on base/env-sessions (71ad4b41d9): programs in a development environment keep running while their window is closed, and a second window attaches with the history.
  - Seen in real containers: detach, attach again, sizes, end, restart of the service, sign-out.
  - The holder is our own and not zmx, which the spec had chosen after a trial. It may stay if it passes that same trial, cell by cell against tmux. If not, zmx takes its place.
  - Not seen yet: all 34 rows in one run, an image, x86_64. Both outside readings come before it merges.
  - No app reaches the socket yet, Terminal neither. That way in is a piece of its own, with a check of the caller.
