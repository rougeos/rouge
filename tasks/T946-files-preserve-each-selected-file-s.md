---
id: T946
title: Files — Preserve each selected file’s identity until the dialog closes
status: queued
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:44Z
parent: T659
---

## Goal

T941 found that the window restoration code discards useful information. Open needs to distinguish a file that disappeared from one on a disk without stable identities. Keep the chooser’s evidence while the person decides, with no open directory handles.

Use the existing listing checks. Reuse the same code for restoring a window wherever practical, without changing how restoration treats an unavailable item. Keep the grant and the response to a replacement in Kit T935 and T929.

## Done when

- [ ] Retain the ordered folder and item answers from Kit at selection. Preserve exact names and distinguish missing, failed and unavailable results. A new listing, selection or cancellation must invalidate an old reply.
- [ ] Cover independent choosers, same-name replacement and cancellation while a read is pending. Check that unrelated rows are never identified and no directory handle remains while choosing.
- [ ] Review the nonvisual chooser and check window restoration and selection on both Linux targets before landing. Leave all grants and replacement policy separate.
