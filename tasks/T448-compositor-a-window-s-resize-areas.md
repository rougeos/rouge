---
id: T448
title: Compositor: a window's resize areas follow its rounded corners
status: in-progress
owner: window edges agent
area: kit
created: 2026-12-22
updated: 2026-12-22T07:53Z
---

## Goal

The owner, 2026-12-21, using the desktop on the laptop:

"Compositor feedback: the resize area for the window in it's corners should take into account the corner radius."

Today the resize band is measured from the window's bounding rectangle: 8 pt outside it, and the diagonal grip is only the small square outside both edges. A window's visible corner is rounded, so that square sits away from the corner a person sees, and the notch between the rounded corner and the rectangle's corner is not a grip at all.

Wanted: the band follows the outline a person sees. Near a corner it hugs the curve, the notch belongs to the diagonal grip, and the diagonal grip reaches some way along each edge from the corner, as a native Mac window's does.

The values (how far along an edge the diagonal reaches, how far inside the outline the grip begins) are a design choice: the agent proposes them from what macOS does, observed from outside, and the owner tries them on the laptop.

## Done when

- [ ] The hit test is a pure function of the window's outline (its rectangle and its corner radius, for a framed window and for a shaped one), with unit tests seen to fail first: the notch, points along the curve, the reach along each edge, a window too small for its corners, a maximized window (no grips).
- [ ] The cursor shown and the resize started agree everywhere (one function decides both); the checks under the headless compositor show a diagonal resize started from the notch and from beside the corner.
- [ ] The desktop workflow green on the exact head; README and the window rules' doc say the rule and its values.
- [ ] The owner has tried it on the laptop and said it is right; their words recorded here.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T07:46Z started
- 2026-12-22T07:53Z Read the hit test (decorations.rs frame_part, window_hit), the cursor (cursor.rs), the shape (shape.rs) and the grabs.
  - Today a press in a shaped window's notch reaches the app (its surface is hit before the frame); in a framed window's top notch it is the bar's top grip or the bar, in its bottom notch the app's.
  - Today the top 4 points of a maximized window's bar are nothing (its grip is refused, and no bar either).
  - Wrote src/grips.rs: one pure function, grip(rect, radius, bar, resizable, point), at first with today's rule unchanged, and its unit tests; running them on the build machine to see them fail.
