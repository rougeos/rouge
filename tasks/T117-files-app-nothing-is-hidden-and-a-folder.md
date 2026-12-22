---
id: T117
title: Files app: nothing is hidden, and a folder opens instantly (D90, D91)
status: queued
owner: apps coordinator
area: apps
created: 2026-12-18
updated: 2026-12-22T03:16Z
---

## Goal

Requirements for the future Files app; no work to start now.

The owner, 2026-12-17: "No concept of hidden files. The user should feel in control and always see what's there. For flatpak apps, I think we'll put their home inside the folder mounted in their own app data or something."

And: "As much as possible we should aim for instant load time when opening a folder.

That will be done through heuristics to preload the content of folders, and register file watchers to update that cache while we maintain it.

This should also be the case when no Files window are visible, so that opening a window is always INSTANT."

When the app is built: a design for each (Q205, Q206), with the OS coordinator where it touches the app model (where a containerized app's home goes) and the guarantees (something keeps the cache current with no window open: D85, D86).

## Done when

- [ ] A design for showing everything (Q205) and for the folder cache (Q206) put to the owner.
- [ ] The Files app shows every entry of a folder, with no setting or key to hide any.
- [ ] Opening a folder the cache holds draws its content in the first frame, with no window open beforehand; measured and held by a check.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-18T01:11Z The owner, 2026-12-17: "The 'nothing runs unseen' rule doesn't apply to our own system apps, especially the Files app, as its such a core part of the DE."
  - So the folder cache may be kept with no window open and no indicator; D85 carries the refinement, and the OS coordinator is told.
- 2026-12-18T22:46Z Held, not worked on: the owner, 2026-12-18, "Actual apps will also be a different coordinator."
  - This task waits for the apps coordinator; the kit coordinator only keeps the watch on the area until then.
- 2026-12-22T03:16Z assigned: apps coordinator
