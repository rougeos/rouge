---
id: T3184
title: Settings: add Dock size setting
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-02
updated: 2027-01-02T01:44Z
blocked: Waiting on continuous Dock size schema/support in T3183
parent: T372
---

## Goal

Expose a Dock size setting in Settings (Desktop & Dock section, aligned with T372) that reads and writes the live dockSettings database so adjusting the size updates the Dock immediately.

The owner, 2027-01-01: "Needed setting: dock size. Also to check: dock behavior when many items."

Depends on T3183 for the continuous numeric dockSettings.size range in shell-dock (existing regular/small values remain supported).

## Done when

- [ ] Settings exposes a Dock size control that live-updates the running Dock and persists across restart
- [ ] Covered by Settings unit/UI checks on both architectures

## Log

- 2027-01-02T01:43Z blocked: Waiting on continuous Dock size schema/support in T3183
- 2027-01-02T01:44Z Settings has no page for the Dock today and writes nothing in the desktop’s store. What it needs is with Kit for T3183: the size as a number with its range, one place to read and write it, and how the dock follows while the slider moves.
  - The page is drawn for the owner first, in the whole Settings window with the way to it: the size, and hiding the Dock, which is only in the Dock’s own menu now.
  - Many items in the Dock is Kit’s part (T3183).
