---
id: T1015
title: Files — Reopen each browser at its saved size
status: in-progress
owner: t1015-files-size
area: apps
created: 2026-12-23
updated: 2026-12-23T20:14Z
parent: T118
---

## Goal

Kit T565 on main now reports the end of a resize and accepts a saved size at the first frame. Use the existing Files SQLite database and window keys under D501. An ordinary new window keeps the current default. Keep the visible size on a small screen separate from the preferred size.

## Done when

- [ ] Preserve existing windows through migration, two independent sizes through restart and the selection and sidebar state through resizing. Ignore invalid saved dimensions. Closing one window retires only its key. A stale callback must leave a replacement window alone.
- [ ] Use the public Kit window contract. Check restore with an explicit key and show that a normal launch stays fresh. Run the relevant checks on both Linux targets before landing. Desktop relaunch itself stays with T423 and T426.

## Log

- 2026-12-23T20:11Z started: Checking T565’s public restore and resize contract against the existing Files window keys and SQLite migrations.
- 2026-12-23T20:13Z Kit reports the whole window in points once on release. The Files startup path claims an initial window before asynchronous folder preparation, so an explicit key needs a size lookup before that render. I will keep width and height outside both navigation and sidebar queries.
- 2026-12-23T20:14Z The worktree now has migration v4 with two nullable REAL dimensions. Early Linux arm64 checks passed the Files typecheck and 72 state and launch tests, including migration rollback, two sizes across restart and independent navigation and sidebar notifications. Adding release and failure checks at the Window interface.
