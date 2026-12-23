---
id: T797
title: Files — Show copy and move progress with transfer speeds
status: in-progress
owner: Files transfers agent
area: apps
created: 2026-12-23
updated: 2026-12-23T12:22Z
parent: T117
---

## Goal

The owner, 2026-12-23

“For the files app: copy/move dialogs. With maybe an option to either pop them out (mac style) or collapse them (Gnome style). Important: show speeds. And maybe have a window way to see a unified view vs a separate view of all copies.”

Compare a compact summary, a window with all transfers and a separate window for one transfer in a single design round. Show speed while data moves. Let a person change the presentation without affecting the work.

## Done when

- [ ] Show multiple generated transfers, including a copy and a move, changing progress and speed. Try collapse, show all, pop out and rejoin. Keep counts and progress consistent.
- [ ] Show preparing, a stalled transfer, completion and a conflict. Avoid invented speed for a same-volume rename. Bring design choices to the owner in this task.
- [ ] Connect the accepted design to real work and verify both architectures and the installed app. Track the transfer lifetime decision separately.

## Log

- 2026-12-23T12:19Z started: Preparing an interactive canvas with generated transfers only. T798 handles rate measurement and T799 covers lifetime.
- 2026-12-23T12:19Z Kit has no linear progress control yet. Requested one through the Apps coordinator.
  - The preview will use Kit window frames in the Files canvas, with one source of transfer data across presentations.
- 2026-12-23T12:22Z The current main checkout lacks a matching local canvas host. The design uses a separate worktree at f0c1236a6 with matching Files and canvas sources and a verified prebuilt module.
  - The preview loader takes the fix from 235667e48 locally. No install or build. Kit T804 tracks the progress bar.
