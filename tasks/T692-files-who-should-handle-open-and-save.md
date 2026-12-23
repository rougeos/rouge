---
id: T692
title: Files — Who should handle Open and Save requests if Files stalls?
status: done
owner: apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T13:56Z
parent: T659
---

## Goal

Files draws the dialogs in its own process (D508, D509). Choose how a sandboxed app gets an answer if Files stops responding while a dialog is open.

The desktop already plans a shared portal service (T340, T341). Kit tested that route against a direct request in T625. The separate question about write access is on T625.

## Choice

If Files freezes while you attach a picture in Mail, who should tell Mail the request failed?

I recommend the desktop’s planned portal service. It can end a stuck request without killing Files or interrupting a copy. You can take as long as you like in a responsive dialog. A fault in that service could also interrupt other desktop requests until it restarts.

A dedicated helper would isolate that failure but add a process. A direct request to Files needs no intermediary, but Mail could wait indefinitely. In every option Files still draws the dialog.

1. Use the shared desktop portal service
2. Use a dedicated helper just for dialog requests
3. Have Files answer the portal directly

Lean: 1

## Answer

- 2026-12-23T13:52Z option 1: Use the shared desktop portal service

## Done when

- [x] Record the choice for the connection to Files. Confirm ownership with Kit and OS.
- [x] Carry the failure and recovery checks into T659, including a cancelled request arriving before the window appears.

## Log

- 2026-12-23T08:38Z started
- 2026-12-23T08:38Z Reviewed the Kit trial with the real portal and stand-ins for Files and the service. With the test interval shortened, a stalled Files returned an error through the service in 3.9 seconds. A direct request was still waiting when the trial stopped it at 20 seconds.
  - A person could keep choosing beyond the deadline while the dialog responded. A late confirmation after cancellation gave the caller nothing. The installed Files app still needs these checks.
- 2026-12-23T08:38Z asked: If Files freezes while you attach a picture in Mail, who should tell Mail the request failed? I recommend the desktop’s planned portal service. It can end a stuck request without killing Files or interrupting a copy. You can take as long as you like in a responsive dialog. A fault in that service could also interrupt other desktop requests until it restarts. A dedicated helper would isolate that failure but add a process. A direct request to Files needs no intermediary, but Mail could wait indefinitely. In every option Files still draws the dialog. (1: Use the shared desktop portal service; 2: Use a dedicated helper just for dialog requests; 3: Have Files answer the portal directly)
- 2026-12-23T08:38Z checked: Carry the failure and recovery checks into T659, including a cancelled request arriving before the window appears.
- 2026-12-23T13:52Z answered: option 1 (Use the shared desktop portal service)
- 2026-12-23T13:53Z Owner, 2026-12-23 at 13:52 UTC, chose option 1, “Use the shared desktop portal service”. Files keeps drawing Open and Save. The shared service handles an unresponsive Files process.
- 2026-12-23T13:55Z Kit confirmed the shared backend, routing and parent window. OS confirmed activation, image wiring and image checks for a frozen Files window and a stopped service. Apps owns cancellation and making sure a pending copy can continue. T625 separately settled file access in D239.
- 2026-12-23T13:56Z checked: Record the choice for the connection to Files. Confirm ownership with Kit and OS.
- 2026-12-23T13:56Z done

## Result

Recorded the owner’s choice in D521 on main at 753db269d. Kit and OS confirmed the shared service, parent window and image work. Files owns the chooser and its cancellation.

T659 carries the checks for a stalled dialog, a late confirmation and a crash. D239 separately covers read-only viewers.
