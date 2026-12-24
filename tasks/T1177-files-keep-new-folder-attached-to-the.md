---
id: T1177
title: Files — Keep New Folder attached to the folder where naming began
status: queued
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T02:17Z
parent: T634
---

## Goal

In the browser, New Folder reads the current path when the name is submitted. Reproduce what happens if a delayed naming prompt starts in one folder and ends after navigation to another folder, a replacement or a return visit.

Carry the original visit and parent through the prompt. Reuse the existing edit lifetime and the safe creation operation. Keep the browser read-only and the separate Save request unchanged. This is controller work with generated folders.

## Done when

- [ ] Confirm a late or canceled naming attempt writes nowhere after navigation, a replacement folder or closing the view. Handle a valid retry after a name conflict, repeat submission and a successful operation followed by a selection failure.
- [ ] Check both a controlled prompt and a Linux fixture. Keep the original location and the precise name. Report the point after which cancellation cannot undo a creation. No new UI or live commands.
- [ ] Review the implementation, verify both Linux targets in the combined build and land it.
