---
id: T1207
title: Files — Open a temporary window when Files cannot save its place?
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T04:01Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T856
---

## Goal

Files normally remembers each window across restarts (D501). In T1206 it could read Home but opened no browser when the window database was full or busy. That can keep someone from freeing space.

Decide what a new window can offer in this situation. Never overwrite a saved window, substitute a different folder for a failed restore or retry a file operation automatically.

## Choice

When Files can read a folder but cannot save a new window, should it open a temporary window so you can free up space?

I recommend opening the requested folder with a notice that this window will not reopen after a restart. Closing it and opening a new window would try normal saving again. Existing saved windows would stay intact.

Only the window’s place and layout would be temporary. Changes to files would be real.

1. Open a temporary window with a notice
2. Offer a choice between a temporary window and Retry
3. Show the error and offer Retry only

Lean: 1

## Done when

- [ ] Record how Files should handle a new window when the window database is full or busy, including what to do after storage recovers.

## Log

- 2026-12-24T03:48Z started
- 2026-12-24T03:48Z asked: When Files can read a folder but cannot save a new window, should it open a temporary window so you can free up space? I recommend opening the requested folder with a notice that this window will not reopen after a restart. Closing it and opening a new window would try normal saving again. Existing saved windows would stay intact. Only the window’s place and layout would be temporary. Changes to files would be real. (1: Open a temporary window with a notice; 2: Offer a choice between a temporary window and Retry; 3: Show the error and offer Retry only)
- 2026-12-24T04:01Z T1208 reproduced the proposed fallback in 18 controlled cases, including a copy, a Save dialog and returning to normal storage. Existing saved windows stayed intact.
  - An unreadable database and exhaustion of the physical disk remain untested. No fallback ships yet.
