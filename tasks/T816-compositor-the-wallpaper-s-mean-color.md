---
id: T816
title: Compositor: it paints a window's chrome, tinted by the wallpaper
status: in-progress
owner: t061-frost
area: kit
created: 2026-12-23
updated: 2026-12-23T12:49Z
parent: T612
---

## Goal

The compositor's half of T612's tint (D238).

An app tells the fill its chrome would have; the compositor paints it over the blur and under the app's picture, 30% of the way to the wallpaper's average in hue and strength of color, with the lightness and the opacity kept.

No app is told the wallpaper's color, so the protocol's sentence stays true: nothing of what is behind a surface is ever sent to a client.

It is built with a color given by a check. The real one comes with T810, when the compositor draws the wallpaper itself.

Any app can reach this protocol, so both outside readers read it before it merges.

The plan is section 7 of `kit/docs/proposals/wallpaper-tint.md`, on T612's branch.

## Done when

- [ ] rouge_material_v1 version 2: one request, set_fill, a color with its opacity; no event is added, and a version 1 client is unchanged
- [ ] The fill is drawn whether the blur is or not: turned off, failed, past its limits, on the processor's painter, for a client that is stopped or dead. Never a hole
- [ ] The tones in light and dark against the note's numbers
- [ ] The average is taken once, when the wallpaper changes, one per display; a window that moves costs nothing
- [ ] Both outside readers have read it, and what they found is settled, before it merges
- [ ] Green in the desktop workflow, read by the coordinator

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
