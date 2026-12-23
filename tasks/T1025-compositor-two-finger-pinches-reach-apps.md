---
id: T1025
title: Compositor: two-finger pinches reach apps
status: in-progress
owner: t369-scroll
area: kit
created: 2026-12-23
updated: 2026-12-23T20:35Z
---

## Goal

Two-finger pinches reach apps in our compositor.

The owner asked for pinch zoom on 2026-12-15 (specs/02-desktop-environment.md). Today the compositor passes no pinch on, so an app such as a browser or a picture viewer cannot zoom with the fingers.

Pinches with three fingers or more stay the desktop's (T629).

## Done when

- [ ] An app that has the pointer gets a two-finger pinch, its scale, its rotation and its end, and a two-finger hold, by the standard protocol; three fingers and more reach no app
- [ ] Our framework's own zoom event works with it on Linux, checked by a headless step on both renderers
- [ ] A pinch that begins over one window stays with it, and ends when that window goes
- [ ] Checked by the coordinator and on main

## Log

- 2026-12-23T20:29Z started: Read so far: two-finger holds already reach apps (T449), and our renderer already takes a pinch on Wayland and gives it to the framework's zoom event. What is missing is only that the compositor passes the pinch on.
- 2026-12-23T20:35Z The compositor passes a pinch of two fingers on (kit/t1025-pinch 88906a36c, from the joint tree's head).
  - It goes the way a hold does: one gesture at a time, to the surface under the pointer, with its scale, turn, travel and end. Three fingers and more reach no app.
  - Written with it: a step of the compositor's check (`pinches`), a pinch in the glide's and the touchpad replay's, and a part of the framework's behavior suite (`pinch`: `onZoom` gets the whole pinch, under both of the compositor's renderers).
  - Nothing has run yet: a hosted job builds and checks it now, and once more with the passing on taken out, to see the checks fail.
