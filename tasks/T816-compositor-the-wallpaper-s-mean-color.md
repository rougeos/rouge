---
id: T816
title: Compositor: it paints a window's chrome, tinted by the wallpaper
status: done
owner: t061-frost
area: kit
created: 2026-12-23
updated: 2026-12-23T14:33Z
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

- [x] rouge_material_v1 version 2: one request, set_fill, a color with its opacity; no event is added, and a version 1 client is unchanged
- [x] The fill is drawn whether the blur is or not: turned off, failed, past its limits, on the processor's painter, for a client that is stopped or dead. Never a hole
- [x] The tones in light and dark against the note's numbers
- [x] The average is taken once, when the wallpaper changes, one per display; a window that moves costs nothing
- [x] Both outside readers have read it, and what they found is settled, before it merges
- [x] Green in the desktop workflow, read by the coordinator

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
- 2026-12-23T13:05Z Run 51336249358 read: only the new step `fills` failed, and the fill was right in each case.
  - The check was wrong three times: only 8 of the 34 windows were in sight, the probe's own socket filled up at 20,000 colors, and at 1.5 on pixman a client's own picture is thought to fade in its outermost pixels (the next run says whether that is so).
  - Found by reading the code again, not by the run: with 8 or more round parts one over the other, a fill could be drawn twice over its inside, and past the next bound over the parts' whole box.
  - Repaired in ee4c16781: each pixel of the parts is drawn once and no other is. A unit test says so over 400 sets of parts, and the step checks one in a picture.
  - Run 51339357238 is started on it. T810's branch is merged into this one when its own run is green (the coordinator, #6003).
- 2026-12-23T13:16Z Green on every part: run 51339357238 on ee4c16781 (arm64; both painters; scale 1, 2 and 1.5).
  - The pixman question is settled: a client's own picture fades in its outermost pixels at 1.5 (170, 209, 249 against 205, 228, 251); the fill's 912 there are all the whole color.
  - 34 windows with 32 blurs admitted: the two left out have their fill. Eleven round parts one over the other: 38,435 pixels judged, none filled twice.
  - A new color over sixteen round parts and the compositor's next answer: 0.4 to 0.7 ms.
  - Not in it: x86_64, which this workflow does not have, a real display, and the wallpaper's real color (T810).
  - The readers' prompt is written, 165,543 bytes, and given to the coordinator.
- 2026-12-23T13:17Z checked: rouge_material_v1 version 2: one request, set_fill, a color with its opacity; no event is added, and a version 1 client is unchanged
- 2026-12-23T13:17Z checked: The fill is drawn whether the blur is or not: turned off, failed, past its limits, on the processor's painter, for a client that is stopped or dead. Never a hole
- 2026-12-23T13:17Z checked: The tones in light and dark against the note's numbers
- 2026-12-23T13:28Z Both outside readers have read it; both ask for repairs in the drawing before it lands. The rulings are with the agent. No second reading: the coordinator reads the repairs.
- 2026-12-23T13:33Z Both outside readers have read ee4c16781 and both say hold, for the rendering. The coordinator has ruled on each point (#6123); the repairs have begun.
  - The main ones: a part that is clipped gets false round corners, corners drawn square show outside the window's curve, and what is kept has no total.
  - Settled by reading: the preparation runs on every way of composing, blur on or off, and a frame owed is asked for with the blur off too.
- 2026-12-23T13:39Z The repairs are written and pushed (3c077f65f, main merged in); run 51346151799 is going.
  - A part that is clipped keeps its own round corners and gets none where it is cut, for the fill and the blur.
  - Where a corner is not cut smooth, the window's curve is drawn in whole pixels, never outside it. It needs no picture, so nothing can make a hole.
  - What all the fills hold is bounded, and a busy window in front keeps no other waiting.
  - New checks: a buffer past the screen, corners in steps, eight windows under a new tint with the blur off, an opaque window over them.
- 2026-12-23T13:51Z Run 51346151799 on the repairs: they compile, the 200 unit tests pass, and part 4 is green. Three parts are red.
  - Clippy: one unused import, removed.
  - Step fills, 3 failures on OpenGL ES and 6 on pixman, all the check's own: a pixel read before its frame, a window meant to cover eight others that did not, and tolerances for the window's own shadow and for pixman's fading at 1.5.
  - What passed, both painters: corners in steps at 1, 1.5 and 2, eight windows under a new tint with the blur off, one new look for each new color.
  - T810's branch is merged into mine and the fills take the wallpaper's color. The second run, on both together, is 51348570020 (c4094eb35).
- 2026-12-23T14:03Z Run 51348570020 (c4094eb35), with the wallpaper joined: the step fills passes whole on both painters, 205 unit tests and clippy pass.
  - Two parts are red for a slip of mine in the new step fill_wallpaper, which stopped the check there, so the steps after it in those parts did not run. Fixed, and tried against stand-ins first.
  - T810's newer commits and main are merged in. The run on all of it is 51350985376 (8b4c90894).
- 2026-12-23T14:19Z Joined with T810 (the wallpaper) and green in the desktop workflow: run 51350985376 on 8b4c90894, all four parts and the touchpad's.
  - The fill takes its tint from the wallpaper's own color, on both painters, at scale 1 and 2, light and dark.
  - Its pictures are in the run, light and dark, scale 1 and 2, each with and without the tint. The two painters' pictures differ by at most 3 levels of 255.
  - Since then: main merged (T683), the largest list's cost in the README, and a check that moves a window with a fill and finds none of it made again. Run 51354132978 is on that head, a50e9f220.
- 2026-12-23T14:30Z checked: The average is taken once, when the wallpaper changes, one per display; a window that moves costs nothing
- 2026-12-23T14:30Z checked: Both outside readers have read it, and what they found is settled, before it merges
- 2026-12-23T14:30Z Green on the head to land, a50e9f220 (T810 and main with T683 in it): desktop run 51354132978, all four parts and the touchpad's, 0 failed.
  - A window dragged across 10 frames carries its fill with it and none of the fill is made again, on both painters.
  - The wallpaper's average is taken once, as the compositor takes the wallpaper. It draws one display today, so there is one average.
  - Not checked: x86_64, a real display, and real apps with the tint, which come with T815.
- 2026-12-23T14:31Z Read by the coordinator: desktop run 51354132978 on a50e9f220, 3,492 lines, 0 failed, on both painters. It lands right after T810, whose six breaks on purpose are being run.
- 2026-12-23T14:33Z checked: Green in the desktop workflow, read by the coordinator
- 2026-12-23T14:33Z done

## Result

On main as 097c1d39. The compositor paints a window's chrome itself, with the wallpaper's tint, and no app learns the color.

Desktop run 51354132978 was read whole: 3,492 lines on both painters, none failed, and the landed compositor is byte for byte the tested one. Both outside readers' findings are settled.

Not seen yet: a real display, and real apps, which come with T815.
