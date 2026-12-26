---
id: T1728
title: Store — Notice a catalog change while the search stays open
status: queued
owner: Store inventory agent
area: apps
created: 2026-12-26
updated: 2026-12-26T17:18Z
parent: T1727
---

## Goal

The OS inventory and Watch now carry the same sourcesMark on the T1707 branch. When those values diverge, the Store can no longer trust that an old search result belongs to the currently enabled source. A database transaction cannot close that gap (T1725).

Use the existing Store subscription to update local inventory even with no app selected. Coordinate with T1652 so a change to open apps and a change of catalog can share a local read. A local update must never look up an install offer on the network.

## Done when

- [ ] Exercise initial loading, reconnect, delayed replies, missing observations and repeated equal events. Check that two changes arriving together do not start competing reads. A failure cannot trigger an endless retry.
- [ ] Connect to the T1727 reader and check a disabled or replaced source and a changed catalog under the same name. Do not accept a previous press or icon for the new result. Preserve the query and any independent source whose identity is still known.
