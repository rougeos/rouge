---
id: T629
title: Compositor: virtual desktops, and trackpad gestures to move between them
status: in-progress
owner: t369-scroll
area: kit
created: 2026-12-23
updated: 2026-12-23T20:38Z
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
- 2026-12-23T20:21Z assigned: t369-scroll
- 2026-12-23T20:21Z started: Reading for the design. First: what several screens (T985) must leave room for, in half a page. Then the page itself.
- 2026-12-23T20:24Z What several screens (T985) must leave room for is written and sent, before the page itself.
  - A window is on a desktop and a desktop is on a screen; a desktop outlives its screen; what is in sight is asked apart from what exists; a screen's scene is a list of desktops with an offset; a window over two screens is a guest on the second.
  - Counted on main: 41 functions of the compositor go through the list of windows. Read one by one, 17 want every window and 24 only what is in sight.
- 2026-12-23T20:28Z The design page is written: desktop/compositor/docs/proposals/several-desktops.md on kit/d-several-desktops (d58126828). Nothing is built, and nothing has been asked of the owner.
  - A row of desktops for each screen. Three or four fingers sideways move along it, the picture follows the fingers, and the keyboard goes to the new desktop at the lift, not at the end of the motion.
  - The first version needs no new touchpad code: the stock input library already reports these swipes as they move. The gestures stage of our own library replaces it later.
  - Found while reading: a hidden window's app would get no frame callback at all, because the library keeps the last screen it was seen on. The page has the remedy.
  - Seven steps, five questions for the owner with a pick each, and a canvas prototype proposed before step 2.
  - Not reached: three user threads cited for macOS were read only as a search's summary, and the page says so.
- 2026-12-23T20:38Z started: The canvas prototype is begun on kit/t629-desktops: a drawn screen with three desktops, moved by the two-finger swipe made for T973. It is there to judge by hand: the wallpaper moving with its desktop or standing still, the gap, how far the fingers go, the dots in the bar. A hosted trial draws it and makes the strokes now. It is not posted to anyone until the coordinator says so.
