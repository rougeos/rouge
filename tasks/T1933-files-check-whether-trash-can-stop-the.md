---
id: T1933
title: Files — Check whether Trash can stop the installation shown in Apps
status: queued
owner: Files actions agent
area: apps
created: 2026-12-27
updated: 2026-12-27T03:07Z
parent: T771
---

## Goal

Check whether Files can use the same cancellation contract as the Store in T1268. Keep this a private replay with simulated service replies. T772 covers the appearance of the row.

The owner in T772, 27 December 2026

“I don't love having 3 states here. Could we get around it by letting the user select installing apps? They won't be able to run those, but could move to trash and that would cancel the install.”

## Done when

- [ ] Identify which current job Files can safely stop, including a job started in the Store, and what happens when it is too late or the service changes.
- [ ] Replay a delayed action against completion, a replacement job, and an update. Show that a stale Trash action never becomes uninstall, removal of data, or a request to cancel the replacement. Identify any missing service or Kit contract.
