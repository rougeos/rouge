---
id: T629
title: Compositor: virtual desktops, and trackpad gestures to move between them
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T11:01Z
---

## Goal

For later, not now. The owner, 2026-12-22, to the coordinator: "To support at some point in the compositor: virtual desktops + trackpad gestures."

What it means for the compositor, as the coordinator reads it:

- Several desktops, each with its own windows, and a way to move between them and to move a window from one to another.
- Trackpad gestures of more than two fingers that the compositor itself answers (moving between desktops, showing every window), following the fingers as they move and not after they lift.

What exists to build on: the touchpad is read by our own library (D222), whose sixth stage is gestures; today it reaches scrolling, tapping and the glide. The motion standard (D229) gives the springs a gesture would end on.

What is the owner's to say when it starts: how the desktops are laid out and shown (a row as on macOS, something else), which gestures do what, and what the menu bar and the launcher show of them. Behavior follows the classic macOS guidelines where they speak (D63).

## Done when

- [ ] A design, with the choices that are the owner's put to them: the layout of the desktops, the gestures and what each does, what the bar shows
- [ ] The touchpad library's gestures stage reports swipes and pinches of three and four fingers as they move
- [ ] Virtual desktops in the compositor, moved between by gesture and by key, checked, landed

## Log

- 2026-12-23T11:01Z The owner, 2026-12-23 (T607): quick switching between window modes (floating, tiling) is wanted, together with several desktops. Whether a mode belongs to one desktop, one monitor or the whole session is part of this design and of T122's (Q167).
