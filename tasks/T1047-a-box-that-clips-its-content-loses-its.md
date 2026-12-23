---
id: T1047
title: A box that clips its content loses its own shadow (Quick Look has none today)
status: in-progress
owner: t317-spell
area: kit
created: 2026-12-23
updated: 2026-12-23T21:49Z
---

## Goal

A box with both `overflow-hidden` and a shadow class draws no shadow. In a browser the same classes draw it: there, clipping applies to the content and not to the box's own shadow.

Quick Look, which apps use, asks for the dialog's shadow and has none today. The quick launcher, the combined launcher and the emoji picker prototypes are the same.

How it was found (T490, 2026-12-23): every picture was drawn again with all shadows taken away. In Quick Look's own pictures only 218 to 268 corner pixels moved at scale 2, and in the emoji picker's 140 to 166. A dialog's picture, which does draw its shadow, moved by 19% to 49%.

The cause, read in the pinned renderer: our backend turns `overflow-hidden` into the renderer's `clip_rounded`, whose own description says that it clips the element and its descendants. The element's shadow is cut with it.

The way around it today is two boxes, the shadow on the outer one, as WindowFrame has it. There the fill has to be on the outer box too when it is translucent (T490).

Nobody works on it yet.

## Done when

- [ ] A box with `overflow-hidden` and a shadow class draws the shadow outside itself, and still clips its content to its round corners; checked by a picture, light and dark
- [ ] The surfaces that gain a shadow are listed with before and after pictures, and put to the owner before it lands: Quick Look first, then the launcher and emoji picker prototypes
- [ ] What it costs a frame is measured, or shown to be nothing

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
