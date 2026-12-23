---
id: T787
title: Task Manager — How should it get running app usage?
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T12:10Z
blocked: waiting for the owner's answer
waiting: the owner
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

## Done when

- [ ] Record the shipping and access decision. Coordinate a limited read-only source with OS and Kit.

## Log

- 2026-12-23T12:10Z started
- 2026-12-23T12:10Z asked: Should Task Manager ship directly with the desktop, like Files and Settings, or as a separately updated Flatpak? I recommend shipping it with the desktop. It can read CPU and memory use for this account’s running apps directly, without a new service. Updates would follow OS releases. A Flatpak could update independently. It would need a limited read-only feed from the desktop. Neither choice grants control over other apps. (1: Ship with the desktop and read this account’s app usage directly.; 2: Ship a Flatpak with a read-only desktop feed.)
