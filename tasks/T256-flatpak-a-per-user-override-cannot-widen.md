---
id: T256
title: Flatpak: a per-user override cannot widen an app's file grant past the system's limit
status: queued
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-19T10:15Z
---

## Goal

From T255's measurement and the desktop coordinator's answer (2026-12-19):
- our system-wide Flatpak override takes away the home and host grants,
- but a per-user override (kept in the person's own settings folder) is applied after it and can give an app the settings folder or the runtime folder back,
- and with them the places the session runs code from.

The store and Settings will only write restrictions there, but that promise would have to be kept by apps not yet written and by anything else that can write that folder.

Make it enforced: our reset applied after the person's override too (a change to our Flatpak patch, D108), or another means that needs no patch, with a test in which a per-user override that asks for the settings folder does not get it.

To weigh first: what a person may legitimately widen for an app (the owner's question on app permissions, T091)

## Done when

- [ ] A per-user override cannot give an app a file grant outside ~/user and its own data, shown by a test in every build
