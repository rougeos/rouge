---
id: T815
title: Framework: a window's chrome is painted by the compositor, with the wallpaper's tint
status: in-progress
owner: t061-frost
area: kit
created: 2026-12-23
updated: 2026-12-23T12:42Z
parent: T612
---

## Goal

The owner chose, in T612 (2026-12-23): "Whole picture. Strong. Chrome. Material.", and then: "Time to go ahead and ship the tinted and double line."

This is the framework's half (D238), and what turns the tint on for our apps.

An app's window already marks its chrome for the blur (`isWindowMaterial`). The framework tells the compositor the fill of that element with its rectangle, and leaves it unpainted. The compositor paints it, tinted. The app learns nothing of the wallpaper.

The order: T622 (the edge), T810 (the compositor draws the wallpaper), T816 (the compositor's half), then this.

The plan is section 7 of `kit/docs/proposals/wallpaper-tint.md`, on T612's branch.

## Done when

- [ ] The marked element's fill is told with its rectangle where the compositor offers version 2 of the material, and painted by the app, untinted, everywhere else
- [ ] An element that moves on a curve paints its own fill: no hole for a frame
- [ ] No hole on the first frame, while a window is resized, and with the blur off
- [ ] The docs say that an app's own picture of its window lacks the chrome's fill; the checks that judged the chrome read the compositor's picture
- [ ] Checked on the compositor's picture in light and dark against the note's numbers; green on arm64 and x86_64
- [ ] The coordinator has looked at a real desktop with tinted windows before the owner is told

## Log

- 2026-12-23T12:39Z Proposed change of plan, waiting for the coordinator's word: the compositor paints the tinted fill itself, so that no app learns the wallpaper's color.
  - The app tells its fill with its rectangle (`set_fill`, version 2 of the material protocol) and leaves it unpainted.
  - Written in the design note, section 7 (kit/t612-wallpaper-tint, d66a04a71). Nothing of it is built.
  - The first form of this task (the app tints its own fill) was written but never compiled or committed, and is stopped.
- 2026-12-23T12:42Z The coordinator agreed (#5817): this becomes 'the framework tells its fill and leaves it unpainted', and comes after T816. Nothing to do here until then.
