---
id: T1379
title: Settings — Watch the active account’s storage report through Kit
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T10:04Z
parent: T803
---

## Goal

Give Settings T802 a watched, read-only storage family in the framework helper for the per-account report in OS T803. Reopen the current file by name after atomic replacement. Use the service’s time since boot including sleep. A missing, expired or unavailable reading clears prior data.

Keep whole, partial and missing values separate, including zero. Expose the view and opaque account keys only as supplied. Keep writable free space separate from the shared upper bound.

## Done when

- [ ] Exercise a replacement at equal totals, administrative rights lost, two folders with no account, service stop and return, unreadable data and expiry after 30 seconds. No previous administrator detail survives a change or loss of access.
- [ ] Publish the typed reader and subscription contract to Apps. Check both Linux architectures, including reopening an atomic replacement, and document behavior on unsupported systems.
