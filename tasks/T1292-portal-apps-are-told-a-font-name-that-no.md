---
id: T1292
title: Portal: apps are told a font name that no font has
status: queued
owner: t245-app-delivery
area: os
created: 2026-12-24
updated: 2026-12-24T06:50Z
parent: T1240
---

## Goal

Sandboxed GTK 4 apps draw in the system's font.

On the lab PC (image of f63033f09) Calculator draws in DejaVu Sans. Our portal service tells apps the font "Inter 9.75", and no font has that name: inside the sandbox and outside, fc-match finds InterVariable.ttf for "Inter Variable" and something else for "Inter".

The desktop corrected the name on main (e03d4ead8, T340). The image builds the portal service from a pin of its own, os/elements/services/portal/portal.bst, which stayed at f377f97f, the commit before it.

F15 did not see it: it accepts both names.

## Done when

- [ ] The portal service is built from the same commit as the rest of the desktop, and moves with each pin
- [ ] The image's test asks inside a sandboxed app that the font name it was told finds the interface font's own file; red with the old pin
- [ ] Seen on the lab PC: Calculator draws in the interface font
