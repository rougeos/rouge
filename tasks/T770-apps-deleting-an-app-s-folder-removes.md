---
id: T770
title: Apps: deleting an app's folder removes the app
status: queued
owner: coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T11:46Z
---

## Goal

Deleting an app's folder, ~/apps/<app id>, removes everything of that app.

The owner, 2026-12-23: "do we also store the flatpak inside the app folder? This way a single folder deletion really deletes everything about that app."

What is decided (D32, specs/03 sections 4.2 and 9) and not built:
- The folder holds the app's data and a small record that says the app is installed. The program itself is in the account's one Flatpak installation, ~/config/flatpak, where apps share their runtime.
- When a folder goes, the system removes the rest: the program, runtimes no other app needs, the permissions given, the menu entry, the default-app choices.
- When a folder comes back, from history or a backup, the app is installed again.

Today nothing writes the record and nothing watches the folder: an app whose folder is deleted by hand stays installed.

To settle in the design: which program does it (a small service of the account, or the store), an app that is running, an app of the image (its folder's deletion resets it, the app stays), and that no clean-up runs before a restored account's apps are back.

## Done when

- [ ] An app installed in an account has its record in its folder
- [ ] The folder deleted while signed in: the program, its permissions and unused runtimes are gone within a minute, seen in the image test
- [ ] The folder deleted while signed out: the same at the next sign-in
- [ ] The folder put back from history: the app is installed again with its data
- [ ] An app of the image: deleting its folder resets it and it still starts

## Log

- 2026-12-23T11:46Z Coordinator: the owner's next idea builds on this: Files shows the apps folder as a list of apps, and a double click starts one (T771, area apps). Deleting one there needs this clean-up
