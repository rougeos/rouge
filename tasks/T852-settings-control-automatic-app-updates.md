---
id: T852
title: Settings — Control automatic app updates
status: in-progress
owner: t643-preview-window
area: apps
created: 2026-12-23
updated: 2026-12-23T15:48Z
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
- 2026-12-23T15:47Z started: Checking the automatic update setting against generated service replies in isolation. Kit owns the Settings design in T372. No system changes or modifications to the pending design.
- 2026-12-23T15:48Z The Settings design already separates Update Apps Automatically from updating idle apps. This trial concerns the first setting only. Stage B gives Watch and SetUpdates no common sequence. A delayed Watch snapshot could otherwise undo a newer confirmed value.
  - Testing one observer shared by Settings windows and a new subscription boundary when resolving a write. A lost reply needs a distinct Settings read.
