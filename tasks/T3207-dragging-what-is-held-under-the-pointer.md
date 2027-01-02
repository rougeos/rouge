---
id: T3207
title: Dragging: what is held under the pointer has no piece of the window around it
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T08:17Z
parent: T780
---

## Goal

While something is dragged, only the thing itself is under the pointer, not a square of the window it came from.

Found in the design round of the dock's Trash (T2884). Read in the code, not seen on a real desktop yet: the picture of a drag is the item's rectangle cut out of its window, with the window's background. Over a wallpaper that is a white square in light and a black one in dark.

- It hides what it is held over: a file of 96 points covers the whole Trash in the dock
- The picture is made by the renderer, so this may be a change in our fork

The look is settled with the owner in T2884, where the demo shows it.

## Done when

- [ ] A file dragged out of Files, as an icon and as a row of the list, shows its icon and name only, with what is behind it visible around them
- [ ] The picture is somewhat see-through, so that what it is held over stays visible; several files show how many they are
- [ ] The same for every app on our framework that drags rows or items, with nothing for the app to do
- [ ] Checked on both processors, and looked at on an image in light and dark

## Log

- 2027-01-02T08:14Z Where it is made, read in the code and not tried:
  - The renderer's fork draws the whole last frame again and cuts out the item's rectangle (crates/rune-shell/src/drag_out/snapshot.rs, called from drag_out/start.rs). Our side gives no picture of its own (kit/crates/backend-rune/src/carried.rs).
  - A clear background alone is not enough, since our root element fills the window's background. Only the dragged element and its children must be painted, on nothing, with the opacity.
  - The fork has a start for that: its drags inside an app already paint one element alone (crates/rune-runtime-paint/src/runtime/paint/build/drag_preview.rs).
  - In the library, the gray shape behind a selected icon is part of the item: the icon grid needs a way to leave it out, and rows of a list need the same decision.
- 2027-01-02T08:17Z Correction to the goal: the look is not settled yet. The demo in T2884 shows a proposal, 75 percent opaque with nothing around it, and the owner has been asked about it there.
