---
id: T852
title: Settings — Control automatic app updates
status: queued
owner: Apps coordinator
area: apps
created: 2026-12-23
updated: 2026-12-23T14:18Z
parent: T498
---

## Goal

The owner chose automatic app updates by default in T516 (D410). Show the service’s current value and let the person change it. Explain when staged versions take effect. The setting covers the Store itself.

Use sample data to design the pending and unavailable states. Keep a missing reading distinct from a disabled setting. The system service owns the value.

## Done when

- [ ] Review the setting with the owner in the Settings design. Show on, off, pending, failed and unavailable readings without changing the system.
- [ ] Verify changes and externally changed values against the real service on both targets. Restart Settings and verify it uses the confirmed service value.

## Log

- 2026-12-23T14:18Z OS proposes Settings and SetUpdates. While a change is pending, show it as pending. Use the saved value in the reply, including when different from the request. A lost reply requires a new reading. Watch also carries external changes. A missing value stays unknown.
