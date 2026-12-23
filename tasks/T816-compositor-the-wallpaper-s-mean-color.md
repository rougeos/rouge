---
id: T816
title: Compositor: the wallpaper's mean color, told to the windows that use the material
status: in-progress
owner: t061-frost
area: kit
created: 2026-12-23
updated: 2026-12-23T12:49Z
parent: T612
---

## Goal

The second half of T612's tint: the framework's part draws a tint it is given, and this gives it.

The compositor takes the mean color of the whole wallpaper and tells it to each window that uses the material. This turns the tint on.

It waits for the wallpaper as a picture drawn by the compositor (T810): the picture is then there to read. Reading it back from today's wallpaper program would be work thrown away.

Any app can reach this protocol, and its text says today that nothing of what is behind a surface is ever sent to a client. That sentence has to change, so both outside readers read the change first.

The plan is in `kit/docs/proposals/wallpaper-tint.md`, section 7, on T612's branch.

## Done when

- [ ] The mean of the wallpaper's picture, one per output, taken when the picture is made or changes and at no other time
- [ ] rouge_material_v1 version 2: a tint event on the material object, sent when the object is made, when the color changes and when the window's output changes, whether the blur is drawn or not
- [ ] The protocol's text says what an app learns: one color, the same wherever the window is on that output
- [ ] Both outside readers have read it before it merges
- [ ] Checked: the event on a change of wallpaper and of output, and none while a window moves; a version 1 client is unchanged
- [ ] The owner sees tinted windows on the real desktop

## Log

- 2026-12-23T12:39Z Proposed change of plan, waiting for the coordinator's word: the compositor paints the tinted fill itself, so that no app learns the wallpaper's color.
  - The app tells its fill with its rectangle (`set_fill`, version 2 of the material protocol) and leaves it unpainted.
  - Written in the design note, section 7 (kit/t612-wallpaper-tint, d66a04a71). Nothing of it is built.
  - It would come before T815, and could start with a color given by a check, before T810 lands.
- 2026-12-23T12:42Z started
- 2026-12-23T12:42Z The coordinator agreed to the plan (#5817): the compositor paints the tinted fill, and no app is told the wallpaper's color. The order is T622's edge, T810, T816, T815. This starts now, with a color a check gives.
  - The conditions: a window never shows a hole (the fill is drawn with the blur off, on the CPU painter, and for a client that is slow or died); a client that asks learns nothing back, and the docs say its own snapshot lacks the fill; both outside readers before it merges.
  - What 'done' means now, in place of the tint event above: version 2 with set_fill; the fill drawn wherever the surface is; tinted 30% in Oklab, in light and dark, against the note's numbers; a version 1 client unchanged.
  - The branch is kit/t816-material-fill.
- 2026-12-23T12:47Z The coordinator, on #5812: the plan changes. The compositor draws the window's fill, tinted, over the blur; the app only tells its fill (T815) and learns nothing of the wallpaper. The Done-when items that speak of a tint event to the app are replaced by the design's section 7. Start now with a color given by the check.
- 2026-12-23T12:49Z First form written and pushed (4c57269b2); nothing of it is compiled yet.
  - The fill is a scene element of its own (src/fill.rs), in front of the blur and behind the surface, so that no cap or failure of the blur can leave a hole. The protocol's version 2 has set_fill, one color; no event was added.
  - No cross-fade: the wallpaper itself changes in one frame (T810), and the tint changes in that same frame.
  - A new step of the headless check, fills: tones against the design's numbers, the blur off, failing and past its caps, fullscreen, a stopped client, a killed one, a popup, a layer surface.
  - The desktop workflow is started by hand on it; the build machine has 12 jobs waiting.
