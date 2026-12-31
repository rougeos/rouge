---
id: T2943
title: Choosing a folder: an app of the system asks for one with the standard dialog
status: in-progress
owner: t2943-choose-folder
area: kit
created: 2026-12-31
updated: 2026-12-31T12:28Z
parent: T2726
---

## Goal

Settings lets a person choose which folders a development environment may use (T2726). The owner asked for the standard folder picker there.

The library can serve such a dialog, for Files. It cannot ask for one.

The way is the ordinary request that any app makes, for a folder. A program of the system is in no sandbox, so it gets the folder's real path, and no other app is given access to anything.

It can be built and used with a fake now. On a computer it works once the dialogs are turned on (T659, T1701). Until then the call says that no dialog can be shown.

## Done when

- [ ] One call in the system's library opens the folder dialog over the asking window and gives the folder's real path, a cancel, or that no dialog can be shown
- [ ] Only a program outside a sandbox gets a real path; one inside is told so, and never gets a path that a service cannot use
- [ ] A window that closes, a second request and a dialog service that ends are handled, each with a check that was red before
- [ ] A fake for the canvas, a page in the docs, and Apps is told
- [ ] Tried once from Settings on an image that has the dialogs

## Log

- 2026-12-31T11:58Z assigned: t2943-choose-folder
- 2026-12-31T11:59Z Apps also needs to know before the first press whether a folder can be chosen, so that a button can be off from the start. Added to the work.
- 2026-12-31T11:59Z started
- 2026-12-31T11:59Z Sent the coordinator the call's names (chooseFolder, folderChooser, fakes). Now reading the portal front end 1.22.1 and the framework's bus code.
- 2026-12-31T12:13Z Call, chooser source and fakes written and pushed to kit/t2943-choose-folder (8a52a51f23). Front end 1.22.1 read: the file chooser is exported only where a service is set up, so asking its version says whether there is one. Trial build running on a hosted runner.
- 2026-12-31T12:28Z Handoff: code and tests pushed to kit/t2943-choose-folder (8a52a51f23), not yet compiled or run green; hosted trial gh-52962060975 is running. Note in build/handoff-kit/T2943.md.
