---
id: T1405
title: Files — Move a folder while another window is still working inside it
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:56Z
parent: T1362
---

## Goal

T1362 reserves the exact source of a move. Check a second browser moving the containing folder to Trash or renaming it while Files acts on an item inside. Follow the file and the recovery path if the original name is reused.

Use disposable folders and current entry points. Check the existing protection first. Leave the choice about moves between disks to T1297.

## Done when

- [ ] Compare both operation orders with a neighboring folder, reuse of the original location and a held native reply. Check what reached disk, which status the browser got and whether Undo or Put Back is still accurate.
- [ ] Record a repeatable example. Distinguish what the browser can do from what requires a Kit change. Do not change production code or add a lock without a demonstrated need.

## Log

- 2026-12-24T10:52Z started
- 2026-12-24T10:54Z The T1362 guard reserves the selected name within its parent. A folder entry has a different key from an item inside it. The browser transfer controller accepts regular files only. Rename and Trash accept folders.
  - Replaying the mounted controllers with a held response and exact generated items. The current browser screen does not bind these commands yet, so this checks controller reachability.
- 2026-12-24T10:56Z In the first 96 generated cases, eight incoming moves reported confirmed when the item was already under the renamed or trashed folder. Four had the old path reused with an unrelated file, which stayed intact.
  - The original was recoverable with the folder. Moves out of the folder were accurate. A separate control with a competing Rename of the same item returned EBUSY.
