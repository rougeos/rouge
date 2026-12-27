---
id: T2036
title: Files — When should a connected disk become available?
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2026-12-27T11:43Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T2031
---

## Goal

Keep the disk visible when it is connected. Decide when Files should ask the system to mount an ordinary unlocked volume. This choice is independent of the checks for a safe eject.

A backup drive that someone has already set up has its own schedule. A locked volume still needs authorization.

## Choice

Imagine plugging in a drive with two volumes, Photos and Archive. Both appear in Files. When should the system mount them?

On demand keeps Archive idle if you only open Photos. Mounting both on connection makes them ready before your first click. Neither needs to open a new window.

1. Mount each volume when I open it in Files or a file dialog.
2. Mount eligible volumes automatically when I connect the disk.

Lean: 1

## Done when

- [ ] Record the choice in the Files spec and tell OS and Kit which interactions they need to support.

## Log

- 2026-12-27T11:43Z asked: Imagine plugging in a drive with two volumes, Photos and Archive. Both appear in Files. When should the system mount them? On demand keeps Archive idle if you only open Photos. Mounting both on connection makes them ready before your first click. Neither needs to open a new window. (1: Mount each volume when I open it in Files or a file dialog.; 2: Mount eligible volumes automatically when I connect the disk.)
