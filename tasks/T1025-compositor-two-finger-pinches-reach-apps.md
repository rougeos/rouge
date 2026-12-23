---
id: T1025
title: Compositor: two-finger pinches reach apps
status: done
owner: t369-scroll
area: kit
created: 2026-12-23
updated: 2026-12-23T22:44Z
---

## Goal

Two-finger pinches reach apps in our compositor.

The owner asked for pinch zoom on 2026-12-15 (specs/02-desktop-environment.md). Today the compositor passes no pinch on, so an app such as a browser or a picture viewer cannot zoom with the fingers.

Pinches with three fingers or more stay the desktop's (T629).

## Done when

- [x] An app that has the pointer gets a two-finger pinch, its scale, its rotation and its end, and a two-finger hold, by the standard protocol; three fingers and more reach no app
- [x] Our framework's own zoom event works with it on Linux, checked by a headless step on both renderers
- [x] A pinch that begins over one window stays with it, and ends when that window goes
- [x] Checked by the coordinator and on main

## Log

- 2026-12-23T20:29Z started: Read so far: two-finger holds already reach apps (T449), and our renderer already takes a pinch on Wayland and gives it to the framework's zoom event. What is missing is only that the compositor passes the pinch on.
- 2026-12-23T20:35Z The compositor passes a pinch of two fingers on (kit/t1025-pinch 88906a36c, from the joint tree's head).
  - It goes the way a hold does: one gesture at a time, to the surface under the pointer, with its scale, turn, travel and end. Three fingers and more reach no app.
  - Written with it: a step of the compositor's check (`pinches`), a pinch in the glide's and the touchpad replay's, and a part of the framework's behavior suite (`pinch`: `onZoom` gets the whole pinch, under both of the compositor's renderers).
  - Nothing has run yet: a hosted job builds and checks it now, and once more with the passing on taken out, to see the checks fail.
- 2026-12-23T20:59Z A pinch of two fingers reaches the app under the pointer, on kit/t1025-pinch (dcc1836cc). Checked in a hosted trial on Linux arm64 (gh-51433243562, not a landing check).
  - The compositor's steps that touch it (pinches, holds, glides, scrolling, touchpad, protocol, the touchpad's replay): 311 lines on both renderers, none failed. 282 unit tests, clippy clean, there and in the touchpad's workspace.
  - The framework's zoom event: a pinch in and out, one after resting fingers, one whose pointer leaves the window, three fingers. All as wanted, under the compositor's two renderers. The canvas's own zoom check passes too.
  - With the passing on taken out, 24 lines of the compositor's check and 8 of the framework's fail, so they do see it.
  - A pinch stays with its window: when the pointer leaves, a window opens on top, a move or a menu starts, or the window goes away, it ends there and no other window gets anything of it.
  - Not checked: a real touchpad, and the whole compositor check, which is the joint tree's. A pinch on the laptop is worth a minute at the next trial there.
- 2026-12-23T20:59Z checked: An app that has the pointer gets a two-finger pinch, its scale, its rotation and its end, and a two-finger hold, by the standard protocol; three fingers and more reach no app
- 2026-12-23T20:59Z checked: Our framework's own zoom event works with it on Linux, checked by a headless step on both renderers
- 2026-12-23T20:59Z checked: A pinch that begins over one window stays with it, and ends when that window goes
- 2026-12-23T21:05Z Read whole by the coordinator and merged into the fifth tree (kit/joint-e0 at 2307dd7cf).
- 2026-12-23T22:16Z Judged in the fifth tree's run 51443097444: every line of the part pinch passes on both painters (8 s). Real fingers are still to be tried on the laptop.
- 2026-12-23T22:44Z checked: Checked by the coordinator and on main
- 2026-12-23T22:44Z done

## Result

On main in 4884741a2: two fingers' pinches reach apps, tried with made ones; kit run 51450202634 and desktop run 51450207748, read job by job (Linux arm64 and macOS). With real fingers it is on the list of the laptop's next trial.
