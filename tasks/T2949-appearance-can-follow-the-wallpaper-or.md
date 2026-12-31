---
id: T2949
title: Appearance can follow the wallpaper or keep a chosen accent
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T12:10Z
parent: T497
---

## Goal

The approved Personal setup screen has a Match Wallpaper switch. Pick Sunset, then Glacier. Orange should become blue when matching is on. Turn matching off and pick Sunset again. Blue should stay blue.

Kit exposes the accent color and the path of a wallpaper copy. Apps needs to distinguish matching from a manual choice even when their colors are identical, including after reopening setup or changing the wallpaper in Settings.

## Done when

- [ ] Agree with Apps how the setting and the matching accent for a built-in picture are stored and read. Describe what happens for a picture chosen outside the collection.
- [ ] Check both directions, an unchanged color, a restart and a refused write. Provide the interface and its fake for setup and Settings.

## Log

- 2026-12-31T12:10Z Proposed to Apps: a setting of its own, apart from the accent, so that equal colors never matter. The system changes the accent with the wallpaper while it is on; choosing an accent by hand turns it off.
  - Built-in pictures carry their accent; a person's own picture takes the nearest one, or none where the picture has no clear color.
  - Begins after T2947, in the same part of the code.
