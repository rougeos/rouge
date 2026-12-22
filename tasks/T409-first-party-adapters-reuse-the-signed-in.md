---
id: T409
title: First-party adapters reuse the signed-in system account
status: done
owner: account integration agent
area: apps
created: 2026-12-22
updated: 2026-12-22T03:56Z
parent: T405
---

## Goal

Trace the owner’s future no-second-account requirement against local sign-in, hosted and self-hosted services, and sign-out. Identify which parts remain open.

## Done when

- [x] Report what the shared interface needs and what the system account already provides.

## Log

- 2026-12-22T03:53Z started
- 2026-12-22T03:53Z D149 and D150 set goals for sync and self-hosting. Q148 leaves account provisioning and server coverage open. The current system sign-in opens local storage.
- 2026-12-22T03:53Z Reported the same signed-in identity with optional service access. Disconnecting a service leaves local login intact.
  - Keep server changes distinct from going offline. Preserve unsent changes without forwarding them to another destination.
- 2026-12-22T03:53Z checked: Report what the shared interface needs and what the system account already provides.
- 2026-12-22T03:56Z done

## Result

D500 records reuse of the signed-in system account. Spec 19 separates that direction from the current local sign-in and the future service authorization choice in Q501.
