---
id: T715
title: Files — Keep the selection after a rename or a new folder
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:17Z
parent: T634
---

## Goal

Connect the existing local operations to the window that requested them. Select the new name in the saved window state after success. Preserve the original selection if the operation fails.

Keep the live actions out of the design sample. Use generated homes and the existing SQLite schema. Respect later navigation and selection changes.

## Done when

- [ ] Follow the exact item key after success in the original window. Reopen the window and verify the saved result.
- [ ] Exercise collisions, a second window, later selection changes, navigation away and back, and closing during an operation. Keep later user actions intact.
- [ ] Review and land the nonvisual change after the Linux checks on both architectures.

## Log

- 2026-12-23T10:17Z started
