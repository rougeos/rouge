---
id: T507
title: Terminal — Open a shell in the selected development environment
status: queued
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-28T10:13Z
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
- 2026-12-28T09:55Z The owner in T1796, 28 December 2026 UTC
  - “For our own terminal, even if CTRL was chosen, I still want CTRL+C and CTRL+V to work directly to copy and paste. The trick will be to only handle as COPY when text is selected.”
  - Control-C without selected text still reaches the foreground program. Check both cases and Control-V alongside the D435 clipboard rules. Kit is tracking the desktop choice in D257.
- 2026-12-28T09:55Z Agreed the Apps side of the revised T826 design with OS. Confirmed the draft now keeps the session id, name and reason for sessions ended by a network restart, an explicit stop or an engine failure until sign-out. Reconcile the list after reconnecting. A lost connection by itself does not mean a program exited. Check a real environment with the per-account network in T2143.
- 2026-12-28T10:13Z T2349 tracks the owner’s Terminal exception in both desktop keyboard configurations. Include Command shortcuts in the checks when Command is selected.
