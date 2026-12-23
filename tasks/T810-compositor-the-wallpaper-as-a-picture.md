---
id: T810
title: Compositor: the wallpaper as a picture, with no program of its own
status: queued
owner: t451-window-align
area: kit
created: 2026-12-23
updated: 2026-12-23T12:24Z
---

## Goal

The largest single cut of T323: the background is a program of its own today, 183 MB on the test PC, to draw a gradient.

The compositor shows the wallpaper as a picture instead, painted once by the painter it already runs for window frames, and again when the wallpaper, the screen or the scale changes. The owner was told with the question of T323 that a wallpaper on the desktop is then not animated, while the lock screen's still can be, and answered without objecting (D236).

## Done when

- [ ] The compositor draws the wallpaper from a picture on every screen and scale, with the rounded areas as today; checked on both renderers
- [ ] The blur behind windows and the wallpaper's tint (T612) read the same picture
- [ ] No background program runs in the session; memory before and after measured on the test PC
