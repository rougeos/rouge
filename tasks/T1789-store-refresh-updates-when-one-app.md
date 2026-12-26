---
id: T1789
title: Store — Refresh Updates when one app finishes on its own
status: queued
owner: Store integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T20:59Z
parent: T1786
---

## Goal

In T1786 two detail pages saw the installed build change. Updates still showed the old build and offered the same update again. The OS can start a single update after the app closes, without a new Update All group.

Refresh local inventory after an individual update finishes. Keep the existing behavior for groups and reconnects. The action receipts, catalog schema and visual design stay unchanged.

## Done when

- [ ] Reproduce a stale entry, then test automatic and manual completions, a repeated reply, a reconnect, and a group updating its parts. Avoid extra reads for every part. Keep current action ownership and cancellation rules.
- [ ] Check the Store tests and types with a clean install, compare against the latest inventory reader, and review Linux results for both architectures before landing.

## Log

- 2026-12-26T20:59Z Kit accepted this change for build 33. The T1786 candidate applies to the Store reader in build 32. The installed observer for OS comes first in T1787.
