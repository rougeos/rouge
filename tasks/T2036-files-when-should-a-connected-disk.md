---
id: T2036
title: Files — When should a connected disk become available?
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2026-12-27T12:32Z
blocked: waiting for the owner's answer
waiting: the owner
parent: T2031
---

## Goal

Keep the disk visible when it is connected. Decide when Files should ask the system to mount an ordinary unlocked volume. This choice is independent of the checks for a safe eject.

A backup drive that someone has already set up has its own schedule. A locked volume still needs authorization.

## Choice

Your drive has two volumes, Photos and Archive. Both show up in Files immediately. When should their files be ready?

If the drive stays connected and powered through sleep, open volumes stay open. If USB power drops, the computer treats it as a new connection, even if you never unplugged it.

The third option would reopen Photos if you had it open and a matching volume returns shortly after wake. It would wait for you to unlock your screen. An identical copy could match.

No option resumes interrupted writes or renews old document access. If the wake trial falls short, the third option would require a click after power loss.

1. Open each volume on first click, including after USB power loss.
2. Open all eligible volumes automatically on connection and after wake.
3. Open on first click. After wake, automatically reopen the volumes I was using.

Lean: 3

## Done when

- [ ] Record the choice in the Files spec and tell OS and Kit which interactions they need to support.

## Log

- 2026-12-27T11:43Z asked: Imagine plugging in a drive with two volumes, Photos and Archive. Both appear in Files. When should the system mount them?
  - On demand keeps Archive idle if you only open Photos. Mounting both on connection makes them ready before your first click. Neither needs to open a new window.
  - (1: Mount each volume when I open it in Files or a file dialog.; 2: Mount eligible volumes automatically when I connect the disk.)
- 2026-12-27T12:32Z reworded: Your drive has two volumes, Photos and Archive. Both show up in Files immediately. When should their files be ready?
  - If the drive stays connected and powered through sleep, open volumes stay open. If USB power drops, the computer treats it as a new connection, even if you never unplugged it.
  - The third option would reopen Photos if you had it open and a matching volume returns shortly after wake. It would wait for you to unlock your screen. An identical copy could match.
  - No option resumes interrupted writes or renews old document access. If the wake trial falls short, the third option would require a click after power loss.
  - (1: Open each volume on first click, including after USB power loss.;
  - 2: Open all eligible volumes automatically on connection and after wake.;
  - 3: Open on first click. After wake, automatically reopen the volumes I was using.)
