---
id: T1187
title: Files — Select only the directory returned by New Folder
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T02:36Z
parent: T634
---

## Goal

T1182 reproduced a second directory taking the name between creation and refresh on Btrfs and ext4. T1177 selected that replacement. Use the directory Kit returns in T1164 to verify the result while the original directory is still open.

Keep the immediate Save operation unchanged. The visible command stays in T634.

## Done when

- [ ] Create the named folder under the original parent, then compare it with the returned handle after refresh. Preserve the edit lifetime, the exact name, conflict retries and cancellation. Close every handle.
- [ ] Exercise replacement by another directory, unproven creation, failure after creation and normal selection. Verify the real disk cases, document the last possible race and do not retry a write that may have succeeded.
- [ ] Review with T1177 and T1164, then verify the combined work on both Linux targets before landing.

## Log

- 2026-12-24T02:36Z started
