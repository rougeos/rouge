---
id: T2011
title: Task Manager — Check that the native names helper exits after the last window closes
status: in-progress
owner: Task Manager reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T08:47Z
parent: T1997
---

## Goal

T1997 showed that the last reader closes the input of a simulated helper. Check that the Linux helper itself leaves, including when two readers share it and a reader returns quickly. Use generated declarations and a disposable session. Keep the design round unchanged.

## Done when

- [ ] Exercise the real helper and the Kit reader. Observe child starts, exits, and fresh names for both close orders and a quick return. Keep any blocked coverage explicit.
- [ ] Review the raw results and report any remaining worker or stale name to Kit.

## Log

- 2026-12-27T08:47Z started: Trace the Linux names helper through two Task Manager readers, close in either order, then return with a changed generated declaration.
