---
id: T341
title: Portals: the desktop's backend in the image (element and wiring)
status: in-progress
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-23T15:07Z
---

## Goal

The desktop's portal backend is in the image and wired, when the desktop's coordinator has it (its task T340): one session service of ours for the portal interfaces that show or hold something of the desktop's, the appearance settings first.

Found on 2026-12-21: the image ships xdg-desktop-portal with no backend, so nothing can ask whether the system is light or dark.

The service is the desktop's code. Ours: its element, the portals.conf that names it for each interface it implements and nothing for the others, its unit in the session, and the two outside readings before it merges, since every sandboxed app reaches it.

## Done when

- [ ] An element for the backend, in the TEST image
- [ ] portals.conf names it for the interfaces it implements; a portal with no backend answers at once that it is not there
- [ ] A sandboxed app reads the appearance through the portal, under the Flatpak ceiling
- [ ] Both outside readings done before the merge

## Log

- 2026-12-23T13:53Z Coordinator: the owner's answer on T692 (2026-12-23, option 1: 'Use the shared desktop portal service') adds the file dialogs to this service. An app's Open and Save requests go through it to Files, and Files draws the dialog.
  - The base's part stays as written, with one addition: the service starts Files' dialog program when it is not running, and a stalled Files or a stopped service gives the waiting app an error, never a silent wait. Both are tested in the image.
  - Waits for T340, the service itself, which has no one on it today.
- 2026-12-23T13:59Z started
- 2026-12-23T13:59Z Coordinator: Kit has given the portal service to an agent (T340), and its wiring is settled before the code: names, unit, files, and that it only reads one settings folder.
  - Step 1 is light and dark, the accent, contrast and reduced motion. File dialogs and notifications come later in the same program.
  - The base's part can begin now: the configuration with no backend at all (an app then gets a clean 'not there' at once), and the folder ~/config/desktop, made at each sign-in for every account.
  - The rest waits for the program's first commit. Both outside readings are mine to run on it.
- 2026-12-23T14:30Z Coordinator: the owner's answer on keeping the screen on is D241: any app may, while its window can be seen, and the menu bar shows which one. It holds for the portal's request too, so the image's portal has to pass a sandboxed app's request to the compositor, which knows what is seen. A closed lid and Sleep always win. The portal's half comes after its first step (light and dark).
- 2026-12-23T15:07Z started
