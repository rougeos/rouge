---
id: T1077
title: Files — Keep Quick Look separate from the Save draft in a live chooser request
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T22:04Z
parent: T659
---

## Goal

A person can compare a picture in Save while keeping a different filename in the name field. Open and Save can also use a filter that hides some files. The preview, the visible rows and the check for an existing destination must agree about which item they mean.

Rehearse the combined controllers on generated files before connecting the preview to the desktop.

## Done when

- [ ] Combine the request adapter, folder activation and Quick Look with a filtered listing. Open two independent requests. Check that a late picture, a folder change or a changed filter never swaps a preview or alters the draft.
- [ ] Dismiss the preview while retaining the chooser, then cancel a caller during a read. A preview must never submit a choice. A hidden existing file still needs a fresh Replace decision for its exact destination.
- [ ] Report the controller wiring and any gaps with repeatable checks. Keep the actual Escape key, window focus, the design round and installed desktop behavior with T659.

## Log

- 2026-12-23T22:04Z started: Rehearsing Quick Look with the signed T1072 and T1069 controllers on private generated listings. Checking independent dialogs, late reads and exact Replace destinations.
