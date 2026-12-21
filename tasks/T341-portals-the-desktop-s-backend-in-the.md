---
id: T341
title: Portals: the desktop's backend in the image (element and wiring)
status: queued
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T11:48Z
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

