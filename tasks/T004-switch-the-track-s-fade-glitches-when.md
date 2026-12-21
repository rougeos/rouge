---
id: T004
title: Switch: the track's fade glitches when interrupted
status: done
owner: scrolling agent
area: kit
created: 2026-12-16
updated: 2026-12-16T22:45Z
---

## Goal

The owner: "The switch background fade animation is glitchy when it gets interrupted (quick flick back and forth)."

## Log

- 2026-12-16T22:45Z started
- 2026-12-16T22:45Z done

## Result

Cause: the instant pressed color replaced the fading track color with the pressed color of the state the fade was heading to.

Fixed in the backend (a press over a fading fill is drawn as a shade over what is on screen). Eight interrupted-toggle checks on drawn frames; on `main`.

Not verified: the Mac's GPU painter, dark mode on drawn frames.
