---
id: T284
title: Text: one focus ring around a link that wraps, instead of one per line
status: in-progress
owner: t154-logical-borders
area: kit
created: 2026-12-21
updated: 2026-12-24T07:19Z
blocked: waiting for the owner's answer
waiting: the owner
preview: page Before and after
---

## Goal

Owner, 2026-12-21, answering T212, on a link that wraps over two lines, whose keyboard focus rings (one per line) touch: 'would it be tricky to merge the area when there's overlap so that it's just one big area?'

The coordinator's answer: not very; it is the same one-outline shape over several line boxes that the text selection is getting (T207), so it follows that work.

## Choice

When a link wraps over two lines and has the keyboard focus, the ring is now one outline around the whole link instead of one box per line. Open Preview shows it beside the old one: two lines, three lines, two links side by side, and right to left.

Where the two lines do not touch, each keeps its own box, as you asked for only where they overlap.

Does the new outline look right to you?

1. Yes, ship it
2. Not yet: I say what to change

Lean: 1

## Done when

- [ ] An inline run that wraps (a link over two or more lines) shows one focus ring around the union of its line boxes, rounded at its outer corners, instead of one ring per line
- [ ] Checks from the pixels at scale 1 and 2, and the canvas entry 'inline runs' under Components / Text showing it
- [ ] Shown to the owner in the canvas

## Log

- 2026-12-24T05:22Z assigned: t154-logical-borders
- 2026-12-24T05:26Z started
- 2026-12-24T05:27Z Finding: the renderer draws an inline link's ring, not Kit: one inset rounded ring per line box, for both the keyboard focus (LinkPaint::ring) and the canvas's forced focus (span_ring). Kit never sees the line boxes. So the change is a renderer patch; proposed to the coordinator before building.
- 2026-12-24T05:57Z The plan is agreed: the renderer draws the ring of a link in a text, so it is a patch there, off by default and turned on by Kit. Where the boxes of two neighboring lines overlap, one outline goes around both; where they do not, each line keeps its own. First is shown that the boxes meet at our own line heights. Pictures go to the coordinator and then to the owner before any further check.
- 2026-12-24T06:01Z Coordinator agreed (terms in its message). Built on kit/t284-one-ring (442c97ca5): kit turns on El::ring_one_shape for a paragraph with a ringed link; renderer patch in kit/patches/rune/proposed/text-rings-one-shape.patch (not in the pin: the branch compiles only once a pin carries it). Hosted job gh-51522787297: whole component pictures before and after, the line boxes at each size, keyboard against forced ring.
- 2026-12-24T06:46Z The proposed renderer patch now draws sides of joined boxes that differ by no more than a ring width as one side (head 43667a9e7). Full hosted check gh-51529597843 is running; pictures go to the coordinator when it has been read.
- 2026-12-24T06:55Z Built as a proposed renderer patch with kit's opt-in (kit/t284-one-ring, head 43667a9e7).
  - Hosted job gh-51529597843 passed (a trial, not a check): 222 component pictures a scale, 218 identical, 4 differ, only in ringed text cases.
  - The keyboard ring and the forced ring differ in 0 pixels.
  - Line boxes meet at every theme size; text-2xl, which the theme does not have, leaves 1 pt and gets two rings.
  - Waiting on the coordinator's look, then the owner's. Pixel checks and the changes entry are not written yet.
- 2026-12-24T06:59Z The coordinator's look at the pictures: one outline that follows the lines, in light and dark, at both scales. Back for one thing: some outer corners are square and the others round, and the inner ones are all sharp. Then the owner sees it.
- 2026-12-24T07:14Z Every corner of the joined ring is now round, outer and inner, with the same radius (kit/t284-one-ring, head 4d7551ad3).
  - A check for square outer corners fails on the previous patch's pictures and passes now and on the rings without the change.
  - Hosted job gh-51532309034 passed (a trial, not a check). Waiting on the coordinator's look.
- 2026-12-24T07:19Z Every corner is round now, at both scales, in light and dark. Seen by the coordinator beside the old rings; a page with both side by side is made for the owner.
- 2026-12-24T07:19Z asked: When a link wraps over two lines and has the keyboard focus, the ring is now one outline around the whole link instead of one box per line. Open Preview shows it beside the old one: two lines, three lines, two links side by side, and right to left. Where the two lines do not touch, each keeps its own box, as you asked for only where they overlap. Does the new outline look right to you? (1: Yes, ship it; 2: Not yet: I say what to change)
- 2026-12-24T07:19Z preview: page Before and after
