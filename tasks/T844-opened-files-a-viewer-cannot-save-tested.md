---
id: T844
title: Opened files: a viewer cannot save, tested both ways
status: in-progress
owner: coordinator
area: os
created: 2026-12-23
updated: 2027-01-01T04:29Z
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
- 2026-12-31T16:50Z unblocked
- 2026-12-31T16:50Z The opener (T2904) is on main with desktop 86, which image 37 takes. The first item, from Files, is being written as rows of the image's own test now. The Open dialog's item waits for the dialogs.
- 2026-12-31T16:56Z started
- 2026-12-31T16:56Z Writing the first item as rows of G12 (branch base/read-only-open, local): two tests' apps that differ only in the tag, opened with the framework's opener.
- 2026-12-31T17:05Z G12 rows committed on base/read-only-open (9e97094994, local). Tried without an image with the opener built from desktop 86, Flatpak 1.18.6 and document portal 1.22.2 in a throwaway container: all 9 rows pass; with the tag left out of the viewer the tag row and the viewer's write, shorten, replace, remove and file rows fail. check-sources passed. Not run on an image.
- 2026-12-31T17:06Z Read and accepted: G12 now opens a file in a viewer and in an editor as Files does, and checks that the viewer cannot change it.
  - In a container all 9 rows pass; without the viewer's tag six are red.
  - It is in image 37's branch and has not run on an image yet, so the item stays open until 37's run.
- 2027-01-01T00:40Z Image 37's full run on x86_64: a viewer opened from Files reads its file and can neither write, shorten, replace nor remove it; an editor saves its own. One row was red by the test alone: it looked for the apps' entries in Flatpak's usual folder and not in the image's. Repaired, and running again on the built image.
- 2027-01-01T01:19Z Passes on image 37 (G12, all rows, run 53063612373): the viewer's tag is in its entry alone, the viewer cannot change its file, the editor can.
- 2027-01-01T02:30Z On main with image 37 (02c7e56a1a).
- 2027-01-01T04:26Z The real Preview (trial id, installed on image 37, both processors) is given a document it can read and cannot write, replace, remove or add beside; a neighbor is not visible. This is apart from the earlier test viewer's pass.
- 2027-01-01T04:29Z On image 37 a document given to Preview could be read, and not written, replaced or removed, on both processors. The neighbor and the person's folders were not visible. The same held for a document picked in the Open dialog, tried on x86_64. Opening from Files itself waits for T2992.
