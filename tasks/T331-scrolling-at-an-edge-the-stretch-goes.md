---
id: T331
title: Scrolling: at an edge the stretch goes farther than a native Mac list's
status: in-progress
owner: scroll edge agent
area: kit
created: 2026-12-21
updated: 2026-12-21T10:49Z
---

## Goal

The owner, 2026-12-21:

"I think out bounce scrolling, when at an edge, still allows us to go way farther than macOS."

Our scrolling is meant to be a native Mac list's (D62; kit/docs/scrolling.md), and the fixtures say the stretch under the fingers matches. The owner's hands say it does not, somewhere.

Find where: from the recordings of the owner's own gestures in the canvas (the gesture recorder has been on all day), which views and which kind of arrival at an edge go deeper than a native list would for the same input (a pull while at the edge; a flick whose glide reaches the edge; a view whose content fits and bounces all the same; a view that pans both ways; a second pull before the return has ended), and by how much.

Then make it match, and add the case to the fixtures so it stays matched.

## Done when

- [ ] From the owner's recordings: each arrival at an edge, its deepest stretch against what a native list gives for the same input, by kind of arrival and by view; the cases where ours is deeper named, with numbers
- [ ] The cause of each (the stretch's formula, the glide's speed carried into the edge, the return's start, a view's length used for the limit, an axis)
- [ ] The fix, with a fixture for each case that fails before and passes after, against the native list's recording
- [ ] A switch in the canvas entry 'Glide and stretch' to compare before and after; the owner has tried it

## Log

- 2026-12-21T10:41Z started
- 2026-12-21T10:47Z Measured: every arrival at an edge in the owner's canvas recording of today (rec-79; rec-80 is empty so far).
  - Only the canvas's sidebar was recorded (its frames); no 'Glide and stretch' list was open, the stage's offsets are not recorded. The sidebar's visible height, fitted from its held pulls: 995 pt (max error 0.03 pt).
  - 4 arrivals, all at the sidebar's top: a glide into the top at about 2,000 pt/s (18.5 pt deep; a native list gives 0.009 u, 18: the same); a slow pull (4.4 pt); and, just before the remark, ten fast flicks at the top, each started while the last one was still returning and lifted past the edge at 6,000 to 20,000 pt/s (the cap): 62, 94, 112, 107, 140, 142, 251, 148, 273, 278 pt deep.
  - The depth comes after the lift: the return's speed term, (s0 + 0.31 u t) e^(-12.5 t) with u the finger's speed, adds up to 130 pt to the stretch under the fingers.
  - Native, for the same input: the owner's own recordings on a native list (2026-12-16 and 17, 480 pt tall, height checked from its knob on 1,192 frames) hold 38 lifts past the top of the same kind, up to 244 pt deep. Replayed through a model of our physics (which reproduces the owner's sidebar frames within 2 pt at every peak), ours is deeper on 37 of them: median 1.09 times the native peak (p10 1.02, p90 1.14).
  - Fitted on those native returns, the native list's speed term is 0.82 to 0.89 of ours at every speed (1,100 to 20,000 pt/s), a constant factor: about 0.27 in place of 0.31.
  - Table, the owner's ten flicks, ours (recorded) / native (that fit, the sidebar's height) / ratio: 62/55/1.12, 94/84/1.12, 112/102/1.11, 107/95/1.12, 140/125/1.12, 142/130/1.09, 251/231/1.09, 148/135/1.10, 273/257/1.07, 278/260/1.07.
  - So by these numbers ours goes 7 to 12% farther on the owner's gesture, not 'way' farther; the native list on the owner's own fingers went to 244 pt with the same flicks.
- 2026-12-21T10:48Z Correction to the count above: 37 native lifts past the top (one of the 38 lifted inside the content); ours deeper on 36, median 1.09 (p10 1.06, p90 1.14, from 0.99 to 1.16).
- 2026-12-21T10:49Z The coordinator, on the first table: 7 to 12% deeper on the recorded flicks is a real difference and is fixed (the return's speed term, 0.31 to about 0.27, the old value on a switch), but it does not explain 'way farther'. Asked of the agent before the search is closed: what proves the carry from a 480 pt native list to a 995 pt view; what a native list does when its content fits, against ours in the Tasks app (not recorded; the most likely place); and the lift during a return, flick by flick.
