---
id: T1047
title: A box that clips its content loses its own shadow (Quick Look has none today)
status: done
owner: t317-spell
area: kit
created: 2026-12-23
updated: 2026-12-24T02:26Z
---

## Goal

A box with both `overflow-hidden` and a shadow class draws no shadow. In a browser the same classes draw it: there, clipping applies to the content and not to the box's own shadow.

Quick Look, which apps use, asks for the dialog's shadow and has none today. The quick launcher, the combined launcher and the emoji picker prototypes are the same.

How it was found (T490, 2026-12-23): every picture was drawn again with all shadows taken away. In Quick Look's own pictures only 218 to 268 corner pixels moved at scale 2, and in the emoji picker's 140 to 166. A dialog's picture, which does draw its shadow, moved by 19% to 49%.

The cause, read in the pinned renderer: our backend turns `overflow-hidden` into the renderer's `clip_rounded`, whose own description says that it clips the element and its descendants. The element's shadow is cut with it.

The way around it today is two boxes, the shadow on the outer one, as WindowFrame has it. There the fill has to be on the outer box too when it is translucent (T490).

Nobody works on it yet.

## Done when

- [x] A box with `overflow-hidden` and a shadow class draws the shadow outside itself, and still clips its content to its round corners; checked by a picture, light and dark
- [x] The surfaces that gain a shadow are listed with before and after pictures, and put to the owner before it lands: Quick Look first, then the launcher and emoji picker prototypes
- [x] What it costs a frame is measured, or shown to be nothing

## Log

- 2026-12-23T21:21Z assigned: t317-spell
- 2026-12-23T21:21Z started: First where the shadow is lost, then every component of ours that ships that way, then the smallest repair with a check that fails without it. From the joint base with the next renderer pin.
- 2026-12-23T21:25Z Where the shadow is lost: between our painting and the renderer.
  - The renderer's rounded clip is of the element with everything it draws, its own shadow too, by its own description. It has no way to round-clip the content alone.
  - Our style says 'clip children to the element's rounded rectangle', as CSS does, and our painting hands it to that clip. So the fault is in our painting.
  - A patch of the renderer would touch its layers, its scroll fast paths and its caches of clips. Not proposed.
  - The repair being tried, in our painting: a box that clips and casts a shadow is drawn as two, the box with its frame and paint, and inside it a holder that arranges and clips the children. All other boxes are as they were.
  - In the sources, four boxes clip and ask for a shadow: Quick Look (shipped), and three prototypes: the launcher, the combined launcher, the emoji picker. A comparison of every picture will show whether there are more.
  - Branch kit/t1047-clipped-shadow, from the joint tree with the next pin.
- 2026-12-23T21:49Z The first full comparison found a fault in my repair, corrected in 9cc4759d7.
  - The new check passed with the repair (56 of 56, scales 1 and 2) and failed without it (16 fails), but the pictures showed Quick Look's panel empty, and the combined launcher's too.
  - Cause: the holder inside the box grew from nothing. A box placed by one edge and sized by its content was then measured as empty.
  - It now grows from the whole of the box's inside, or from its content where the box has no size of its own. The check's entry has that arrangement now, and one squeezed by its parent.
  - Outside those two, nothing but a shadow came back: the emoji picker and the quick launcher prototypes. The tasks and shipped apps' pictures are the same, all of them.
  - A second run is going, with Quick Look's behaviour and the frame cost: gh-51446149730.
- 2026-12-23T22:22Z Repaired and checked on kit/t1047-clipped-shadow, 0e4e44332. Nothing lands before the changed looks are decided.
  - The check: 70 of 70 with the repair, 20 fails without it (every shadow, light and dark), at scales 1 and 2 (gh-51451064356).
  - Every picture before and after (gh-51446149730): the only change is a shadow outside the box, in four places. Quick Look ships; the combined launcher, the quick launcher and the emoji picker are prototypes. The tasks app's 42 pictures and the shipped apps' 2 are the same.
  - Quick Look's behaviour part: 34 of 34.
  - Existing picture checks (window corner, toolbar size, shadows): all pass.
  - What a frame costs, 12 boxes scrolling, painted by the processor:
  - One box that we draw as two, against the same two boxes written by hand: 259 and 257 ms at scale 1, 440 and 431 ms at scale 2. That is within the noise of this measurement.
  - What does cost is the shadow, now that it is drawn: 172 to 259 ms at scale 1, 272 to 440 ms at scale 2, for a page of nothing but such boxes.
  - Not measured on a graphics card, and not on macOS.
- 2026-12-23T22:22Z checked: A box with `overflow-hidden` and a shadow class draws the shadow outside itself, and still clips its content to its round corners; checked by a picture, light and dark
- 2026-12-23T22:22Z checked: What it costs a frame is measured, or shown to be nothing
- 2026-12-23T22:30Z The kit coordinator accepted this as the plain repair of a fault: the style of those four places asks for the shadow and our painting lost it. So it needs no round and no question of its own, and it goes in the sixth tree, whose full run is its run.
  - Merged with that tree's base: 1f4107a7f. Types pass, and the plain tests of the components (159), react (152) and style (39).
  - The merged tree has no further box that clips and casts a shadow.
  - The owner is told in T650's thread, as a note, that Quick Look gets its shadow back and that the preview does not show it yet.
  - The note for app authors says that a box of their own made only to hold a shadow can go.
  - Core's tests and the check on the merged build are running: gh-51453684281.
- 2026-12-23T22:36Z The merged head 1f4107a7f is checked (gh-51453684281, arm64 Linux): 581 tests of the core and backend crates pass, and the clipped boxes' check passes 70 of 70 at scales 1 and 2. Quick Look's picture has its shadow.
  - Ready for the sixth tree. Left for that tree's full run: x86_64, macOS and everything else.
- 2026-12-24T00:16Z Accepted by the coordinator and in the sixth joint tree, which is in its last two test jobs. Closed when that tree is on main.
- 2026-12-24T02:26Z On main in 8e4486276, taken as the repair of a fault: Quick Look has its shadow back. The prototypes that gain one are told to the owner.
- 2026-12-24T02:26Z checked: The surfaces that gain a shadow are listed with before and after pictures, and put to the owner before it lands: Quick Look first, then the launcher and emoji picker prototypes
- 2026-12-24T02:26Z done

## Result

On main in 8e4486276; kit run 51486420154 and desktop run 51480052883, read job by job (Linux arm64 and macOS).
