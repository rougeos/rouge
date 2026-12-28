---
id: T2302
title: Files — Show in Folder from a store app
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2026-12-28T05:59Z
---

## Goal

"Show in folder" in a browser or another app opens Files at that folder, with the file selected.

94 of Flathub's 4,224 apps ask for it through `org.freedesktop.FileManager1`, browsers and GIMP among them. They may reach it (D451), and nothing answers it on our system yet. Files is what should answer.

An app in a sandbox names a file by the path that it sees. Where that differs from the real one, Files needs the real one; the base's coordinator says how, once Apps starts on it.

## Done when

- [ ] In Chromium and GIMP from Flathub, Show in Folder opens Files at the folder with the file selected
- [ ] A file or folder that the asking app may not see is not opened for it, and the answer does not say whether it exists
- [ ] The other calls of the name are answered or refused on purpose, each written down

## Log

- 2026-12-28T05:59Z Queued after the installed document and app launch checks. D451 permits the request. No FileManager1 handler was found in Files or Kit on main.
  - Agree with OS on how to resolve the caller’s path and check its existing access before opening Files. Verify Chromium and GIMP from the store with an accessible item and with refused requests.
- 2026-12-28T05:59Z reworded the title; it was: Files: Show in Folder from an app of the store
