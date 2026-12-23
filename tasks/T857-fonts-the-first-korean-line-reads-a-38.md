---
id: T857
title: Fonts: the first Korean line reads a 38 MB font it does not draw
status: queued
owner: t389-perf
area: kit
created: 2026-12-23
updated: 2026-12-23T14:17Z
---

## Goal

Showing the first line of Korean text makes the renderer read 38.6 MB: the system's font of Han characters is opened, though our own Korean file is the one that is drawn.

Measured by the font work (T251), with our file and without it: the read is not new. On the image it should cost less, because system fonts are mapped there and not read; that is not measured.

Find which step opens the font, and open it only when a character needs it.

## Done when

- [ ] The step that opens the font is named, with a measurement
- [ ] The first Korean line reads our file alone, or the reason why it cannot is written down
- [ ] Memory of an app with Korean on screen, measured on Linux before and after
