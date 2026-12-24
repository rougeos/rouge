---
id: T1355
title: Files — Check what arrived in Trash before offering Undo
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:20Z
parent: T1339
---

## Goal

In T1353 the selected item moved to Work while a Trash move was in progress. A replacement arrived in Trash with a record for the original. Files offered Undo for the wrong item.

A completed move must stay final. Check the item that arrived before reporting success for the selection. Do not undo, retry, overwrite or delete anything automatically.

## Done when

- [ ] Check the actual item under the exact name Kit returns. Offer Undo only for a confirmed match. Keep a missing, different or unreadable destination distinct from an unchanged refusal. Keep the browser listing fresh and close handles on every path.
- [ ] Exercise the overlap from T1353, different and missing items, failed reads, raw byte names, occupied names and an ordinary Undo. Run affected checks and review the integration on Linux arm64 and x86_64 before closing.

## Log

- 2026-12-24T09:19Z started
- 2026-12-24T09:20Z Only useTrashSelection consumes the cache move in app code. Keeping trashed for a confirmed selection, with trashChanged or trashUnverified and the returned key for other committed outcomes. Both will retire any earlier Undo. Adding a before-and-after check against T1353 and the existing Home Trash cases.
