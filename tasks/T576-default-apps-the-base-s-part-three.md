---
id: T576
title: Default apps: the base's part (three readings, the lint, the portal's configuration)
status: queued
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T20:18Z
---

## Goal

The desktop's design for which app opens a kind of file is accepted by the three coordinators (kit T558 part 2, kit/docs/proposals/default-apps.md, 2026-12-22). This is the base's part of it.

Three readings on an image that has the desktop entries' cache (T564), which the design marks untried until they are sent to the desktop coordinator. Then three small pieces, each when the design's step that needs it is built.

## Done when

- [ ] Tried on the image and sent: what GIO answers for a kind with two capable apps and no saved choice, and with the chosen app removed
- [ ] Tried on the image and sent: what a sandboxed app's OpenURI and OpenFile do with no portal backend
- [ ] Tried and sent: that Flatpak exports only files named after the app's id, so an app cannot ship a defaults list
- [ ] The lint refuses executables, shared libraries and desktop entries as kinds an image app opens
- [ ] The portal frontend's configuration names the desktop's chooser, once the chooser's backend exists
- [ ] An image-wide defaults list with its two lint lines, when two apps of the image declare one kind
