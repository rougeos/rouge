---
id: T1405
title: Files — Move a folder while another window is still working inside it
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:58Z
parent: T1362
---

## Goal

T1362 reserves the exact source of a move. Check a second browser moving the containing folder to Trash or renaming it while Files acts on an item inside. Follow the file and the recovery path if the original name is reused.

Use disposable folders and current entry points. Check the existing protection first. Leave the choice about moves between disks to T1297.

## Done when

- [x] Compare both operation orders with a neighboring folder, reuse of the original location and a held native reply. Check what reached disk, which status the browser got and whether Undo or Put Back is still accurate.
- [x] Record a repeatable example. Distinguish what the browser can do from what requires a Kit change. Do not change production code or add a lock without a demonstrated need.

## Log

- 2026-12-24T10:52Z started
- 2026-12-24T10:54Z The T1362 guard reserves the selected name within its parent. A folder entry has a different key from an item inside it. The browser transfer controller accepts regular files only. Rename and Trash accept folders.
  - Replaying the mounted controllers with a held response and exact generated items. The current browser screen does not bind these commands yet, so this checks controller reachability.
- 2026-12-24T10:56Z In the first 96 generated cases, eight incoming moves reported confirmed when the item was already under the renamed or trashed folder. Four had the old path reused with an unrelated file, which stayed intact.
  - The original was recoverable with the folder. Moves out of the folder were accurate. A separate control with a competing Rename of the same item returned EBUSY.
- 2026-12-24T10:58Z Two locked runs gave identical results across 96 cases. The existing path check from Put Back agreed with the actual location for all 36 completed moves, separating eight false confirmations from 28 accurate ones.
  - All 16 occupied folder Undo targets refused replacement. Child Undo refused the wrong parent and remained available, or reported restoreUnverified if it had already moved the file.
  - Replay with bash build/t1405/replay and see build/t1405/README.md. The generated recipient controls replies and uses real local files. Native Linux behavior remains unmeasured. Files can verify the original Home path after Move and retain an unverified result without another lock.
- 2026-12-24T10:58Z checked: Compare both operation orders with a neighboring folder, reuse of the original location and a held native reply. Check what reached disk, which status the browser got and whether Undo or Put Back is still accurate.
- 2026-12-24T10:58Z checked: Record a repeatable example. Distinguish what the browser can do from what requires a Kit change. Do not change production code or add a lock without a demonstrated need.
- 2026-12-24T10:58Z I repeated all 96 generated controller cases. The 96 records matched the previous run byte for byte. Rechecking the current path separated all 28 true confirmations from the eight false ones. Twelve Undo attempts correctly waited for the parent to come back.
- 2026-12-24T10:58Z done

## Result

A folder can move with its contents while Files is working inside it. Repeated the 96-case comparison and confirmed eight misleading move confirmations. T1409 will check the destination again after the native answer.
