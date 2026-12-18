---
id: T115
title: Materials: the desktop example gets draggable windows and translucent window chrome
status: queued
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T00:32Z
parent: T061
---

## Goal

The owner, 2026-12-17, on the Materials entries in the canvas: "In the materials: desktop example. Can we do two things: 1. Make the windows draggable. 2. Make the whole window background transcluent using the new materials. Everything outside of the content part." So in the desktop example the windows can be dragged over the wallpaper and over each other, and a window's whole background (title bar, toolbar, sidebar: everything but its content area) is the translucent material, so that what is behind shows through as it moves; the content part stays opaque.

## Done when

- [ ] In the canvas's desktop example a window follows the pointer when dragged by its title bar, with what is behind it showing through its chrome; the content area is opaque.
- [ ] A check holds the drag (a window ends where the pointer took it) and a picture holds the translucent chrome over the wallpaper and over another window.
- [ ] The cost of a frame while dragging is measured on the CPU painter and said.
- [ ] Checked by the coordinator and on main.
