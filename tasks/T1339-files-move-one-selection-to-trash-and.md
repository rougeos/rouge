---
id: T1339
title: Files — Move one selection to Trash and keep its exact Undo
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:29Z
parent: T819
---

## Goal

Use the private Home volume from T1222. Connect the active selection to the reversible Files operations without changing the window or its shortcuts. If the account has no Trash, report that and do nothing.

A changed window, folder or selection while opening Trash must not send a move for another item. Keep a successful move’s Undo tied to that move through a refresh. Use only generated data. Leave deletion, application removal and other volumes out.

## Done when

- [ ] Check single selection, repeated presses, old handlers, changed rows and closing while opening Trash. Exercise a missing mount and prove that each opened handle closes on success, refusal and error.
- [ ] Check restore with the recorded identity and refusal when a different file occupies the name. Keep the existing user interface and run the controller checks on both Linux targets.

## Log

- 2026-12-24T08:28Z started
- 2026-12-24T08:29Z The cache already checks both views of Home, pins the item and refreshes the listing. The new controller must own the open Trash handle, reject an old selection even before React renders the next one and keep the move result independent of that refresh. Checking whether an ended Files window can still answer a read.
