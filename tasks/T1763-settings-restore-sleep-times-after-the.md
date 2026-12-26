---
id: T1763
title: Settings — Restore sleep times after the service restarts
status: queued
owner: Settings integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T19:26Z
parent: T1751
---

## Goal

T1751 keeps the settings visible through a quiet subscription. After the service restarts the reader can stay disconnected until the person asks again. Restore a previously working subscription for open windows and reread both times without repeating a save.

OS T090 clarifies that, if the saved setting cannot be used, a one-time change resets the other duration to the default in the image. Use the effective pair after a save. Keep the visible T372 design unchanged.

## Done when

- [ ] Use a private stand-in to disconnect and restore a shared reader. Show both windows receive the new pair and current edit permission. Verify quiet reads, recovery delays and cleanup on the final close.
- [ ] Keep refusal or uncertainty about a save separate from connection errors. Check the fallback case and count changes sent. Verify explicit retries cannot create a second live subscription.
