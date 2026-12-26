---
id: T1763
title: Settings — Restore sleep times after the service restarts
status: in-progress
owner: Settings integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T19:38Z
parent: T1751
---

## Goal

T1751 keeps the settings visible through a quiet subscription. After the service restarts the reader can stay disconnected until the person asks again. Restore a previously working subscription for open windows and reread both times without repeating a save.

OS T090 clarifies that, if the saved setting cannot be used, a one-time change resets the other duration to the default in the image. Use the effective pair after a save. Keep the visible T372 design unchanged.

## Done when

- [ ] Use a private stand-in to disconnect and restore a shared reader. Show both windows receive the new pair and current edit permission. Verify quiet reads, recovery delays and cleanup on the final close.
- [ ] Keep refusal or uncertainty about a save separate from connection errors. Check the fallback case and count changes sent. Verify explicit retries cannot create a second live subscription.

## Log

- 2026-12-26T19:34Z started
- 2026-12-26T19:35Z Read D430 and the 03de2965c interface and service. If the saved pair is malformed the service can replace it, applying the image default to the untouched duration. Other failures to read the file can refuse the save. Settings must use the effective pair.
  - The private T1751 model already shares a Watch and treats its silence correctly, but has no schedule for recovering a disconnected stream. Checking the new behavior in a separate copy with generated data.
- 2026-12-26T19:38Z Replayed the unchanged T1751 controller against the pinned Kit helper. Strict types and 50 cases passed. The private socket received 87 calls and all 87 closed. Adding an actual shutdown and restart of the stand-in and a controlled clock for longer outages.
