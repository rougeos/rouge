---
id: T1292
title: Portal: apps are told a font name that no font has
status: done
owner: t245-app-delivery
area: os
created: 2026-12-24
updated: 2026-12-25T07:59Z
parent: T1240
---

## Goal

Sandboxed GTK 4 apps draw in the system's font.

On the lab PC (image of f63033f09) Calculator draws in DejaVu Sans. Our portal service tells apps the font "Inter 9.75", and no font has that name: inside the sandbox and outside, fc-match finds InterVariable.ttf for "Inter Variable" and something else for "Inter".

The desktop corrected the name on main (e03d4ead8, T340). The image builds the portal service from a pin of its own, os/elements/services/portal/portal.bst, which stayed at f377f97f, the commit before it.

F15 did not see it: it accepts both names.

## Done when

- [x] The portal service is built from the same commit as the rest of the desktop, and moves with each pin
- [x] The image's test asks inside a sandboxed app that the font name it was told finds the interface font's own file; red with the old pin
- [x] Seen on the lab PC: Calculator draws in the interface font

## Log

- 2026-12-25T07:59Z checked: The portal service is built from the same commit as the rest of the desktop, and moves with each pin
- 2026-12-25T07:59Z checked: The image's test asks inside a sandboxed app that the font name it was told finds the interface font's own file; red with the old pin
- 2026-12-25T07:59Z checked: Seen on the lab PC: Calculator draws in the interface font
- 2026-12-25T07:59Z Seen on the test PC with the image of 9ce7eb480: Calculator draws in the interface font, and its process has that font's own file open (read in its memory map).
  - The portal service is built from the desktop's pin and has moved with it since.
  - The test in the image is green in main's run 51744577684.
- 2026-12-25T07:59Z done

## Result

GTK apps draw in the interface font on a real computer too; the portal service moves with each desktop version, and a test holds it.
