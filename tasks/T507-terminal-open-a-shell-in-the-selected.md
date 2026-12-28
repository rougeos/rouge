---
id: T507
title: Terminal — Open a shell in the selected development environment
status: queued
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-27T02:14Z
parent: T118
---

## Goal

Follow D502 and T458. Confirm how Terminal enters the chosen environment with OS. The engine and multiplexer remain open (Q150).

## Done when

- [ ] Show the chosen environment and handle its disappearance without falling back to a host shell. Keep system terminal access exclusive to development images.
- [ ] Check the running app from a clean installation on main.

## Log

- 2026-12-23T11:03Z T607 on 2026-12-23 raised a quick way to open a new terminal. Coordinate with Kit T742 when work starts. Consider a temporary console and a new window in the current development environment. The key, presentation and session reuse are open. D502 still applies.
- 2026-12-27T02:14Z The owner chose D435 in T1031. Check direct paste into Terminal and copying from a program. Reply immediately to an OSC 52 read with empty text so an editor can continue. No prompt or preference.
  - Check graphical apps separately under D247. An app with its own window can paste after interaction there. This records the requirement for implementation.
