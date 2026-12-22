---
id: T555
title: Desktop: the bar's overlay and now playing as a real shell piece
status: in-progress
owner: overlays agent
area: kit
created: 2026-12-22
updated: 2026-12-22T17:43Z
---

## Goal

The overlay for volume, brightness and the like, and the now playing indicator, exist as prototypes in the canvas (T194, T313), settled with the owner. On the desktop they are part of the black bar's center.

This task makes them real: drawn by the menu bar's shell piece (T430) on a running session, fed by real values.

What is not known yet and comes first, as a short written design: where each value comes from (the volume and its mute, the brightness, the keyboard's light, Caps Lock; the player's title, artist and state; the sound's spectrum for the visualizer, T313), which of those the base system already offers and which need a task in area os, who hears the volume and brightness keys (the compositor, since no app may take them), and how the bar's center grows below the bar's 28 points without taking the keyboard or the pointer where it draws nothing (T535 touches this).

## Done when

- [ ] A short design: each value's source, what is asked of the OS coordinator as tasks, who takes the keys, how the center's surface grows; read by the coordinator before anything is built
- [ ] The overlay shows on a running session when the volume or the brightness changes, with the motion and the rules of the prototype (exclusive with the expanded now playing)
- [ ] Now playing shows a real player's title and artist; the visualizer follows when its feed exists

## Log

- 2026-12-22T17:43Z assigned: overlays agent
- 2026-12-22T17:43Z started
- 2026-12-22T17:43Z started
