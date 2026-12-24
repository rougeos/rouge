---
id: T284
title: Text: one focus ring around a link that wraps, instead of one per line
status: in-progress
owner: t154-logical-borders
area: kit
created: 2026-12-21
updated: 2026-12-24T06:46Z
---

## Goal

Owner, 2026-12-21, answering T212, on a link that wraps over two lines, whose keyboard focus rings (one per line) touch: 'would it be tricky to merge the area when there's overlap so that it's just one big area?'

The coordinator's answer: not very; it is the same one-outline shape over several line boxes that the text selection is getting (T207), so it follows that work.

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
