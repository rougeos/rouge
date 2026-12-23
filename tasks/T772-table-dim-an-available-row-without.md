---
id: T772
title: Table — Dim an available row without disabling it
status: queued
owner: unassigned
area: kit
created: 2026-12-23
updated: 2026-12-23T11:50Z
parent: T771
---

## Goal

In the Files Apps location, a removed app with saved data stays below installed apps. The owner proposed dimming these rows. The row must still support selecting the app and double-clicking to see reinstall options.

A two-row Table illustrates this. The installed row has a name and image. The removed row has its saved name, image and an explicit Uninstalled label. iconTone affects icons, and isDisabled prevents activation. Files needs a secondary appearance for an interactive row, including its text and image.

## Done when

- [ ] Give Files a way to draw the second row with less emphasis. Keep the explicit status, selection contrast in both appearances, focus, keyboard and pointer activation and accessibility intact.
- [ ] Distinguish enabled rows with secondary styling from disabled rows. Share a candidate with Apps for the T771 design round and coordinate verification with Kit.
