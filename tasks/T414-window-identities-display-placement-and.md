---
id: T414
title: Window identities, display placement and restart ownership
status: done
owner: desktop restoration agent
area: apps
created: 2026-12-22
updated: 2026-12-22T04:21Z
parent: T412
---

## Goal

Reconcile existing decisions, desktop and framework code with restoring app windows across releases. Identify what the desktop owns, what apps need and what exists.

## Done when

- [x] Report relevant rules, code and remaining interfaces.

## Log

- 2026-12-22T04:16Z started
- 2026-12-22T04:16Z The compositor keeps a live window’s preferred bounds across scale changes. The current display backend drives one output without hot-plug.
- 2026-12-22T04:16Z Reported the proposed split between app workspace records and desktop placement by stable window identity.
  - Kit needs a way to supply the identity before mapping. Restore ordinary work separately from the exact restart promise in T112.
- 2026-12-22T04:16Z checked: Report relevant rules, code and remaining interfaces.
- 2026-12-22T04:21Z done

## Result

Confirmed the current window IDs last only for the process and the compositor drives one display. Kit has T423 and T426 for the design.
