---
id: T787
title: Task Manager — How should it get running app usage?
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T14:14Z
parent: T506
---

## Goal

Choose a delivery boundary for Task Manager. The current design shows generated app data. OS reports a signed-in user can read resource counters for their own apps in the session.

## Choice

Should Task Manager ship directly with the desktop, like Files and Settings, or as a separately updated Flatpak?

I recommend shipping it with the desktop. It can read CPU and memory use for this account’s running apps directly, without a new service. Updates would follow OS releases.

A Flatpak could update independently. It would need a limited read-only feed from the desktop. Neither choice grants control over other apps.

1. Ship with the desktop and read this account’s app usage directly.
2. Ship a Flatpak with a read-only desktop feed.

Lean: 1

## Answer

- 2026-12-23T14:12Z option 1: Ship with the desktop and read this account’s app usage directly.

## Done when

- [x] Record the shipping and access decision. Coordinate a limited read-only source with OS and Kit.

## Log

- 2026-12-23T12:10Z started
- 2026-12-23T12:10Z asked: Should Task Manager ship directly with the desktop, like Files and Settings, or as a separately updated Flatpak? I recommend shipping it with the desktop. It can read CPU and memory use for this account’s running apps directly, without a new service. Updates would follow OS releases. A Flatpak could update independently. It would need a limited read-only feed from the desktop. Neither choice grants control over other apps. (1: Ship with the desktop and read this account’s app usage directly.; 2: Ship a Flatpak with a read-only desktop feed.)
- 2026-12-23T14:12Z answered: option 1 (Ship with the desktop and read this account’s app usage directly.)
- 2026-12-23T14:12Z The owner selected option 1 on 2026-12-23.
  - “Ship with the desktop and read this account’s app usage directly.”
  - Sent the scope to OS, Kit and Task Manager. T788 supplies read-only counters. Q503 still covers broader visibility and control.
- 2026-12-23T14:14Z OS opened T853 for the desktop image. Kit T788 provides session app counters. T506 still needs the reviewed window and a comparison against known running apps.
- 2026-12-23T14:14Z checked: Record the shipping and access decision. Coordinate a limited read-only source with OS and Kit.
