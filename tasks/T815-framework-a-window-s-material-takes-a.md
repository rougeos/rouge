---
id: T815
title: Framework: a window's material takes a tint
status: in-progress
owner: t061-frost
area: kit
created: 2026-12-23
updated: 2026-12-23T12:42Z
parent: T612
---

## Goal

The owner chose, in T612 (2026-12-23): "Whole picture. Strong. Chrome. Material.", and then "Let's go to ship the tint."

This is the framework's part. An app's window already marks its chrome for the blur (`isWindowMaterial`); the background of that element takes a tint, and nothing else in the window does.

The tint is a color the window is given at run time. Here only a check gives one, so this piece changes no look alone.

The color itself, the wallpaper's mean, comes from the compositor in a task of its own.

The order: T622's window edge lands first, then this, then the wallpaper as a picture (T810), then the color to the apps.

The plan is in `kit/docs/proposals/wallpaper-tint.md`, section 7, on T612's branch.

## Done when

- [ ] The background of an element marked isWindowMaterial takes the window's tint: 30% of its hue and chroma in Oklab, the fill's own lightness and opacity kept, in both forms (translucent and opaque)
- [ ] With no tint, every picture and every check is as before
- [ ] A change of tint paints the window again and cross-fades; a window that moves paints nothing
- [ ] Checked with a tint the check gives: the tones in light and dark against the note's numbers
- [ ] A workflow run read green on arm64 and x86_64

## Log

- 2026-12-23T12:39Z Proposed change of plan, waiting for the coordinator's word: the compositor paints the tinted fill itself, so that no app learns the wallpaper's color.
  - The app tells its fill with its rectangle (`set_fill`, version 2 of the material protocol) and leaves it unpainted.
  - Written in the design note, section 7 (kit/t612-wallpaper-tint, d66a04a71). Nothing of it is built.
  - The first form of this task (the app tints its own fill) was written but never compiled or committed, and is stopped.
- 2026-12-23T12:42Z The coordinator agreed (#5817): this becomes 'the framework tells its fill and leaves it unpainted', and comes after T816. Nothing to do here until then.
