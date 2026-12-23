---
id: T928
title: Store — Follow an explicit catalog refresh through completion
status: queued
owner: Store inventory agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:05Z
parent: T508
---

## Goal

T913 lets the Store reread its local inventory. Fetching new information from one catalog is a separate, explicit action. With the OS service in T807 this can take about 20 seconds on the first request.

Follow a single Refresh request with the typed Kit reader. The service can continue after the Store disconnects. Show only progress associated with the correct source, and keep access information tied to the selected build.

Build the nonvisual operation with generated sources. Do not contact a real catalog, change applications or modify the registered design.

## Done when

- [ ] Use the public Kit client with generated service answers. Verify waiting, asking, progress, repeated notices, changed and unchanged catalogs, errors and disconnection. A dropped reply must never imply that a server operation stopped.
- [ ] Keep the last inventory available while stale. After completion or an uncertain result, reread the local inventory without repeating Refresh. Check duplicate presses, a source switch and stale progress. Preserve the selected app and its source.
- [ ] Review against T807 and verify both Linux targets before landing. Keep the design and live image checks separate.
