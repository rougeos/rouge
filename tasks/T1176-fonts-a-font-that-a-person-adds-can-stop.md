---
id: T1176
title: Fonts: a font that a person adds can stop an older app from starting
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T02:15Z
parent: T1169
---

## Goal

A font that a person adds must not stop an older app from starting.

T1169 took the older-version links out of the image's own font lists. The computer's font library writes the same links into the person's own list of fonts, and Flatpak shows that list to every app. An app on an older platform reads it and can crash at its start.

Seen on aarch64 with 685 added font faces: Firefox stayed up in 0 of 6 starts, and in 6 of 6 without the links. With six faces of one plain family it was fine, so it depends on the font.

## Done when

- [ ] An older app does not get the person's own font list; it makes its own
- [ ] A font that a person adds is still found by an app on an older platform and by one on the newest
- [ ] The time and the space that an app's own list costs are measured

## Log

- 2026-12-24T02:15Z Queued behind the landing of base/font-dates. T1138's VM disk is kept for it: it has Firefox and Zen on the 25.08 platform, where the crash with a person's own fonts was seen (0 of 6), so the patched Flatpak can be tried on the same case. It is deleted when that trial is done.
