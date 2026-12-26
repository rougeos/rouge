---
id: T256
title: Flatpak: a per-user override cannot widen an app's file grant past the system's limit
status: done
owner: coordinator
area: os
created: 2026-12-19
updated: 2026-12-25T15:27Z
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

- [x] A per-user override cannot give an app a file grant outside ~/user and its own data, shown by a test in every build

## Log

- 2026-12-25T15:27Z checked: A per-user override cannot give an app a file grant outside ~/user and its own data, shown by a test in every build
- 2026-12-25T15:27Z done

## Result

Solved by the permission limit that came after this task was written. It applies after the person's own overrides, so none of them can widen what an app gets.

- Test F16 is in every build. An app asks for the home folder, the settings folder and the runtime folder, once in its own description, once by the person's override and once on the command line. Every write outside ~/user fails.
- It passed in main's last full run (51796899672).
- What a person may allow an app beyond the limit is one file for each app that only the system can write.
