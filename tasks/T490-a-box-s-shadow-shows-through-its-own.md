---
id: T490
title: A box's shadow shows through its own translucent fill
status: in-progress
owner: t317-spell
area: kit
created: 2026-12-22
updated: 2026-12-23T20:54Z
---

## Goal

Found by the painter agent while changing the light window shadow (T155), 2026-12-22: a box's outer shadow is also painted under the box, and shows through when the box's own fill is translucent.

In the pictures, the inside of a translucent sidebar changed by up to 2 levels over about 80% of its area when only the window's shadow changed; an opaque sidebar's inside changed by 0. The agent's reading, not checked in the renderer: the shadow is drawn as a whole blurred shape and the box on top of it. A web browser clips an outer shadow to outside the box.

It predates T155. It matters wherever a material has a shadow: a translucent window in the canvas, a menu, a popover, a panel. Each is darker than its material says, by its own shadow's opacity under it (about 0.42 for the selected light window).

## Done when

- [ ] Reproduced in the smallest case: a translucent box with a shadow over a flat color, the inside measured with and without the shadow; said whether it is the renderer or our painting of the shadow.
- [ ] How much each of our surfaces with a material and a shadow is off today (menu, popover, window in the canvas, the overlays), as numbers, light and dark.
- [ ] A fix that clips an outer shadow to outside its box, at no measurable cost a frame, or the reason it cannot be done; the pictures that change listed, and put to the owner as a design change if any surface visibly changes (they have looked at these materials as they are).

## Log

- 2026-12-23T20:21Z assigned: t317-spell
- 2026-12-23T20:21Z started: First the cause: how the renderer paints an outer shadow under a translucent box, and what our backend asks for. Then numbers for each surface.
- 2026-12-23T20:25Z The cause, read in the pinned renderer: it already keeps an outer shadow out from under a box with a translucent fill or a blur of its own. It leaves it whole under a box with no fill at all, on purpose, for glows (its option shadow_outside turns that off).
  - Our painting does the rest: WindowFrame puts the window's shadow on an unfilled box outside, with the translucent frame inside it, because a clipped box clips its shadow. The desktop painter's shadow piece is an unfilled box too.
  - A menu, the launcher's plates and the other overlays have shadow and fill on one box: expected to be right already.
  - So the candidate is one line in our backend (an outer shadow is always kept outside its box, as CSS has it), and no patch to the renderer.
  - To be measured before it is proposed: the smallest case, every picture before and after, and the partly covered pixels of an opaque window's corners, which could get a lighter fringe.
  - Two hosted jobs on kit/t490-trial (never lands).
- 2026-12-23T20:40Z Measured, the smallest case (hosted job gh-51430346561; a box filled with the material over one flat ground, levels of 255, scale 1 and 2 the same):
  - Shadow and fill on one box, for every shadow token, light and dark: 0 off inside. The renderer is right there.
  - The shadow on an unfilled box around the filled one, as the window frame has it: the active window's inside is up to 13 darker in light and 27 in dark; an inactive one's 8 and 18.
  - Dialogs, the launcher's panel and the lists: nothing inside them moves when every shadow is taken away. They are right today.
  - So it is our painting, and only where the shadow and the fill are on two boxes: the canvas's drawn window, and the desktop painter's shadow piece.
  - First candidate, one line in the backend (always ask the renderer to keep the shadow outside): 0 off inside. Its cost: on an opaque window about 3% of the pixels at each round corner get up to 11 levels lighter, because the cut goes by how much of the pixel is covered.
  - Second candidate, now being compared picture by picture: the window's shadow on the frame itself, no Rust change. The old reason for two boxes (a clipped box clips its shadow) looks out of date: three surfaces clip and keep theirs.
  - On the real desktop the compositor's material leaves the window's own shadow out already (the compositor's agent, read in its source), so there the materials are right, and the canvas is what differs.
- 2026-12-23T20:54Z Correction and progress.
  - Wrong in my last entry: the old reason for two boxes holds. A box that clips its content loses its own shadow; with the shadow on the frame itself the drawn windows had none (job gh-51433224487). That candidate is dropped. Every existing check passed on those pictures, so nothing checks that a drawn window has its shadow.
  - A fault beside this one, older than it: Quick Look's panel, the quick and the combined launcher's panels and the emoji picker clip their content and ask for a shadow, and draw none. With all shadows taken away only 140 to 270 corner pixels move in the pictures of Quick Look and the emoji picker. To be a task of its own, not repaired here.
  - The backend line, every picture before and after (job gh-51430359046): beside the windows with a material, it moves about 220 corner pixels (up to 9 levels light, 3 dark) of every opaque drawn window.
  - How much the canvas's window with a material is off today, over a colorful ground: up to 22 levels too dark in light and 45 in dark, over the whole sidebar and bar. It is easy to see, so it goes to the owner before anything lands.
  - Third candidate, now being compared: for a window with a material, the material is on the outer box that casts the shadow, and the frame inside only clips. No Rust, and opaque windows are not touched.
