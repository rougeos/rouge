---
id: T844
title: Opened files: a viewer cannot save, tested both ways
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-31T09:08Z
blocked: Waits for T625 and T935
---

## Goal

An app that says it only shows files cannot change the file a person gives it (the owner's D239, 2026-12-23). The image tests it both ways a file is given.

- From Files: the opener registers the file as read-only for that app and starts it with the path it got back. No change to Flatpak is needed.
- From an Open dialog: the desktop's portal service answers that the file is not writable.

Waits for Kit's opener (T625) or the file dialog in the portal service (T340), whichever comes first, and for the spelling of the declaration.

## Done when

- [ ] On the image, from Files: a test viewer opens the file and cannot save it, a test editor can, and neither reads the file beside it
- [ ] The same from an Open dialog
- [x] The check of installed entries knows the declaration

## Log

- 2026-12-23T14:01Z Coordinator: the spelling is settled with Kit: X-Rouge-OpensReadOnly=true in the installed entry. The check of the image's entries knows it and refuses a misspelt one (c756f1efa on branch base/virtual-keyboard, which goes with the next image change). A misspelt line would leave a viewer able to write, with nobody told.
  - The two tests on the image wait for the opener and the file dialog.
- 2026-12-23T15:14Z checked: The check of installed entries knows the declaration
- 2026-12-23T16:58Z OS coordinator: the framework can now write the line for a viewer (T920): package.json, kit: "opensReadOnly": true. Head to try: 8f3993c91 on kit/t920-read-only-viewer, 69 of 69 tests of the package.
  - Not tried yet: an installed package on the image. That is the image test still open here; it waits for the pin that carries it.
- 2026-12-29T19:01Z blocked: Waits for T625 and T935
- 2026-12-31T09:08Z Coordinator: the two ways can be tried apart. Opening from Files needs neither the chooser nor the dialogs, but one piece is missing: the opener does not read the line yet (read on main today; T2904, for Kit).
  - The Open dialog reads it already, and waits for the dialogs in Files (T935, T659).
