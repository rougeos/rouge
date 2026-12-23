---
id: T856
title: Files — Keep transfers visible after the last browser closes
status: queued
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T14:21Z
parent: T797
---

## Goal

T799 keeps the work in Files. On closing the last browser, bring back any collapsed transfers in a dedicated window that cannot be closed while needed. Show a conflict there if the transfer needs a choice. Explicit Quit offers finishing then quitting or stopping safely.

Use the existing queue. Keep the production lifecycle and the generated T797 design distinct.

## Done when

- [ ] Show the last-browser close and reopen in the T797 design. Preserve pop-outs and prevent hiding unfinished transfers, including conflicts.
- [ ] Verify the real window lifecycle with Kit, including explicit Quit and a transfer that has committed. Keep one queue and never silently replay interrupted work.

## Log

- 2026-12-23T14:21Z Kit T858 will supply the window close and explicit Quit hooks. Keep the behavior together in Files so the design can be tried separately. OS T859 covers sign-out. On SIGTERM stop safely without opening a late dialog.
