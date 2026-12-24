---
id: T1205
title: Files — Close a browser even if the window database refuses a write
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T03:36Z
parent: T856
---

## Goal

Closing a browser ends its controller before removing the saved window from SQLite. If the write fails, Files may never dismiss the window or open the next one. Reproduce this with a generated database and a competing writer.

Keep the window lifecycle independent of that last write. A real sign-out still retains windows. Protect live transfers and dialogs and make a later Activate usable. Do not introduce a retry or a new recovery policy.

## Done when

- [ ] Show the current behavior when retiring an active browser and a pending restore fails. Include the next activation and the state of the session, database, transfers and dialogs.
- [ ] If reproduced, make the smallest nonvisual correction. Keep actual save errors distinct from success, avoid logging names or paths and exercise ordinary Close and sign-out as controls.
- [ ] Review and verify the change on both Linux targets before landing. Name what happens to a saved row when the database cannot be changed.

## Log

- 2026-12-24T03:36Z started
- 2026-12-24T03:36Z A browser marks its controller finished before removing the stored row. The current close handler clears the active controller and dismisses the window only after the removal returns. The same risk applies to a pending restore. Checking both paths with a locked generated database.
