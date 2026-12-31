---
id: T2853
title: Notes — Include the sandboxed app in a test image for the launcher check
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2026-12-31T05:32Z
parent: T496
---

## Goal

Notes is on main with desktop 82. Image 34 includes the editor, but the list of installed apps omits Notes. Apps needs to open it from the launcher and check that edits survive closing and reopening.

Package apps/notes (com.rougeos.Notes) with the matching framework for a test image on both processors. It uses its own local library. It needs no access to personal files or the network.

Apps will check editing and recovery in T496. This can follow the current image and the work needed for development on the Air.

## Done when

- [ ] A test image builds Notes from the same revision as its framework and checks its declared permissions on arm64 and x86_64.
- [ ] The installed launcher opens Notes on both processors. Tell Apps which image to use for the library checks.

## Log

- 2026-12-31T03:27Z assigned: os-coordinator
- 2026-12-31T03:27Z Coordinator: taken. It follows image 35, which brings the desktop's 83rd build, the names of our own apps and the memory rule. Notes is then added the way Cosmos was: built from the image's pinned desktop, with its permissions checked.
- 2026-12-31T03:29Z Apps checked the declaration and Kit packager at c7b8a5e273. Use apps/notes with com.rougeos.Notes on the same pin as the framework.
  - The runtime is org.freedesktop.Platform 26.08 with com.rougeos.Platform.Kit in lib/kit. Take the matching branch from framework.json. No extra helper or web engine.
  - The only sandbox requests are Wayland and DRI. No network, audio, shared folders or service socket. The standard shortcut setting applies.
  - Kit writes Name=Notes, Exec=start and <name>Notes</name> for com.rougeos.Notes.desktop. Check the installed name through T2851. No release is declared.
  - Notes opens notes.sqlite in its own data folder. A missing private data folder shows a library error, so check that editing is possible. Neither packaging on the image nor launch has been verified yet.
- 2026-12-31T03:29Z Coordinator: the image's test types into a note and finds it after reopening. A window alone proves nothing, as one also opens when the app's own data folder is missing.
- 2026-12-31T04:28Z started
- 2026-12-31T04:32Z Element delivery/notes.bst, its rights list and the G7 rows written on base/notes-app (local, not pushed). Packaging at the image's pin gives Name=Notes and asks for Wayland and DRI only; the rights check refuses each of five added lines. Nothing has run on an image.
- 2026-12-31T04:44Z Committed on base/notes-app (local). The image's override for Notes builds; the source checks pass. The app element, the installation and the launcher test have not run: the first run decides, on both processors.
- 2026-12-31T04:44Z Coordinator: read and accepted. Notes is built at the image's own desktop pin and may use a window and the graphics card, nothing else. The image's test types into a note, closes the app and reads the words back. No image has been built with it yet; its first run starts when image 35's build can be reused.
- 2026-12-31T05:32Z Coordinator: its first run on an image is made together with Terminal's (T2866), to save a build.
