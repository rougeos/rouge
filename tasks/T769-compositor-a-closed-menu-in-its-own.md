---
id: T769
title: Compositor: a closed menu in its own surface fades
status: queued
owner: unassigned
area: kit
created: 2026-12-23
updated: 2026-12-23T11:45Z
---

## Goal

A menu that has a surface of its own closes at once today, while a menu drawn in its window fades (T760).

The app cannot keep the surface for the fade: the popup holds the keyboard and the next press until it is destroyed, so the press after a menu closes would be lost.

So the compositor fades the last picture of a popup that has gone. It animates nothing today, so this is a piece of its own.

## Done when

- [ ] A popup of ours that is destroyed fades by the standard exit (D229), drawn by the compositor from its last picture; a press during the fade goes to what is behind it
- [ ] Reduce Motion: the standard's short fade, in place
- [ ] What it costs a frame is measured, and nothing is drawn once the fade has ended
