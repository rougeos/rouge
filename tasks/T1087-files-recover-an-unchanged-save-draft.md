---
id: T1087
title: Files — Recover an unchanged Save draft after the folder refreshes
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T22:37Z
parent: T659
---

## Goal

In T1085 a second dialog created a folder. The first kept its draft and selection but could no longer confirm. A person should be able to review the current destination without deleting and retyping the name.

Keep the first observation through Replace. A refresh must never silently accept a different parent or file. Keep layout, real grants and any decision on replacement policy separate.

## Done when

- [ ] Reproduce with two dialogs and an unrelated folder change in a generated Home. Keep the original name, location and filter. Tell the presenter when the displayed destination needs a fresh review.
- [ ] Support deliberate review of the current destination without automatic confirmation. Require a separate Save and, for an existing file, a fresh Replace decision. Reject stale actions and late replies after navigation, a new listing, cancellation or an edit.
- [ ] Exercise new and occupied names, hidden conflicts, changed parents and concurrent dialogs. Check scoped types, the controller and both Linux targets before landing with Kit. Leave design and input checks in T659.

## Log

- 2026-12-23T22:35Z started: Reproducing two pending Save requests across sibling folder creation. Checking the boundary between a deliberate destination review, Save and Replace.
- 2026-12-23T22:37Z Reproduced on 6cf9469eb with two Save dialogs and real folder creation in a generated Home. The first kept its selected picture, name, folder and filter. A fresh Save made no read and no pin, and there was no action to review the hidden destination.
