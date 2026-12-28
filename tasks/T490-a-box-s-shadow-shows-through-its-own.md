---
id: T490
title: A box's shadow shows through its own translucent fill
status: done
owner: kit-coordinator
area: kit
created: 2026-12-22
updated: 2026-12-27T05:42Z
preview: canvas kit/t490-shadow: Materials: a window's shadow under its own material (compare)
---

## Goal

Found by the painter agent while changing the light window shadow (T155), 2026-12-22: a box's outer shadow is also painted under the box, and shows through when the box's own fill is translucent.

In the pictures, the inside of a translucent sidebar changed by up to 2 levels over about 80% of its area when only the window's shadow changed; an opaque sidebar's inside changed by 0. The agent's reading, not checked in the renderer: the shadow is drawn as a whole blurred shape and the box on top of it. A web browser clips an outer shadow to outside the box.

It predates T155. It matters wherever a material has a shadow: a translucent window in the canvas, a menu, a popover, a panel. Each is darker than its material says, by its own shadow's opacity under it (about 0.42 for the selected light window).

## Choice

In the canvas, a window's own shadow is also painted under the window. Its see-through sidebar and bar show it as a gray veil.

May I take it away? The sidebar and bar get lighter and show more of the wallpaper's color, most of all in dark. The shadow around the window stays as it is.

Our real desktop already looks like this, so the canvas would show what the desktop shows. You chose the material with the veil on it, so dark may look lighter than you remember.

One cost: in dark, over a very bright wallpaper, the gray sidebar text stands out less than it does in the canvas today.

Open Preview shows both, side by side.

1. Yes, take it away
2. No, I prefer the darker look: make the material itself darker, on the desktop too
3. Not yet: I will say more in the thread

Lean: 1

## Answer

- 2026-12-26T10:21Z option 1: Yes, take it away; Yes, the canvas needs to show exactly what the desktop will show BUT that means we need to re-do a round of picking the material color/opacity, since the design will change. Present choices to me.

## Done when

- [x] Reproduced in the smallest case: a translucent box with a shadow over a flat color, the inside measured with and without the shadow; said whether it is the renderer or our painting of the shadow.
- [x] How much each of our surfaces with a material and a shadow is off today (menu, popover, window in the canvas, the overlays), as numbers, light and dark.
- [x] A fix that clips an outer shadow to outside its box, at no measurable cost a frame, or the reason it cannot be done; the pictures that change listed, and put to the owner as a design change if any surface visibly changes (they have looked at these materials as they are).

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
- 2026-12-23T21:08Z The third candidate holds (job gh-51435963463, every picture before and after, two scales):
  - Every opaque window is the same to the byte: the library, the Tasks app and the apps, 488 pictures, none differ.
  - Seven entries differ, each in light and dark, all with a window on a material: Sidebar scroll fade (three), the Materials desktop, Wallpaper tint, Windows opening and closing, and Buttons on a material (that one by 1 or 2 levels in some 200 pixels). The emoji picker's entry of made-up names differs too, and does so between two unchanged runs.
  - No Rust change, no change to the renderer. On branch kit/t490-shadow.
  - Being measured now, not only read: whether our compositor's own window with a material already looks like the repaired one.
  - The clipped box that loses its shadow has its own task; the painter's shadow piece goes to the compositor's agent.
- 2026-12-23T21:16Z checked: Reproduced in the smallest case: a translucent box with a shadow over a flat color, the inside measured with and without the shadow; said whether it is the renderer or our painting of the shadow.
- 2026-12-23T21:16Z checked: How much each of our surfaces with a material and a shadow is off today (menu, popover, window in the canvas, the overlays), as numbers, light and dark.
- 2026-12-23T21:16Z Measured on our own compositor, not only read (job gh-51438408564: a window that is all material, its shadow on, at scale 1, with the GPU painter's code and the CPU one, levels of 255):
  - The canvas's drawing after the repair differs from the desktop's by 1.4 to 1.6 on average in light and 2.1 to 2.2 in dark, 6 at most: the same as a drawing with no shadow at all.
  - The drawing as it is today differs by 15 to 16 in light and 32 in dark, up to 23 and 44.
  - So the desktop already looks like the repaired canvas. The canvas is what is wrong.
  - What it costs in dark, computed from the material's values: the white text on it stands out less over a bright wallpaper, because the shadow no longer darkens it.
  - Over plain white, names go from 12.3:1 to 6.5:1 and the grayer text from 6.0:1 to 3.8:1. Over yellow and green the grayer text is at 4.1 and 4.3.
  - The desktop has these values already. In light the contrast goes up a little.
  - The check for a drawn window's shadow is on the branch (240e2d01b): outside it at 4 and 12 points, none seen through the material. It passes on the repair and fails on two faults put in on purpose, the shadow under the window and the shadow clipped away, at both scales (job gh-51439494952).
  - The clipped box without its shadow is T1047. The painter's shadow piece is T1048, with the compositor's agent.
  - Left: what a frame costs, being measured, and the owner's word on the look.
- 2026-12-23T21:20Z What a frame costs (job gh-51440017953: windows of the material scrolling, CPU painter, 14 interleaved rounds):
  - At scale 1, 358 ms of processor time a frame before, 317 after. At scale 2, 739 before, 599 after.
  - So the repair costs nothing there; it is 12% and 19% less. Not measured on a GPU.
  - The question for the owner is with the coordinator, with pictures. Nothing lands before the owner's word.
- 2026-12-23T21:21Z preview: canvas kit/t490-shadow: Materials: a window's shadow under its own material (compare)
- 2026-12-23T21:21Z asked: In the canvas, a window's own shadow is also painted under the window. Its see-through sidebar and bar show it as a gray veil. May I take it away? The sidebar and bar get lighter and show more of the wallpaper's color, most of all in dark. The shadow around the window stays as it is. Our real desktop already looks like this, so the canvas would show what the desktop shows. You chose the material with the veil on it, so dark may look lighter than you remember. One cost: in dark, over a very bright wallpaper, the gray sidebar text stands out less than it does in the canvas today. Open Preview shows both, side by side. (1: Yes, take it away; 2: No, I prefer the darker look: make the material itself darker, on the desktop too; 3: Not yet: I will say more in the thread)
- 2026-12-26T10:21Z answered: option 1 (Yes, take it away); Yes, the canvas needs to show exactly what the desktop will show BUT that means we need to re-do a round of picking the material color/opacity, since the design will change. Present choices to me.
- 2026-12-26T10:23Z The owner's yes of 10:21Z comes with a condition: the canvas shows what the desktop shows, and the material's color and opacity are picked again.
  - The round is T1604, with t061-frost. T490's repair on kit/t490-shadow lands together with it, not before: alone it would change the look twice.
- 2026-12-26T10:23Z assigned: kit-coordinator
- 2026-12-27T04:02Z The repair, its compare entry and its check are handed in with T1604's values: kit/t1604-values at ddb7bc208, for the thirty-seventh landing.
  - The check passes at scales 1 and 2 (gh-52052899198). It fails for a shadow under the window (gh-52044819167) and for a window with no shadow (gh-52045465046).
- 2026-12-27T05:42Z checked: A fix that clips an outer shadow to outside its box, at no measurable cost a frame, or the reason it cannot be done; the pictures that change listed, and put to the owner as a design change if any surface visibly changes (they have looked at these materials as they are).
- 2026-12-27T05:42Z done

## Result

On main with the thirty-seventh build (de5dc6aef): the shadow of a drawn window is cast by a box outside its material, so it no longer darkens the inside. The owner chose the look in T1604's round. A check guards it.
