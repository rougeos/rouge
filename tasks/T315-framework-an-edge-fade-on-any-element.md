---
id: T315
title: Framework: an edge fade on any element, and a fade for cut-off text
status: in-progress
owner: framework agent
area: kit
created: 2026-12-21
updated: 2026-12-21T09:38Z
---

## Goal

Two design rounds on 2026-12-21 needed the same thing the framework does not have, and each stood in for it with something that shows:

- Notifications (T203), the owner: "The controls on hover shouldn't change the layout. Let's have them be on the right, and have them fade the last line of text to their left." Stood in for by a ramp in the box's color, which shows as a lighter patch on a banner's see-through material.
- Now playing (T313), the owner: "we need to fade-truncate the end of the title/band name if too long." Stood in for by a sideways scroller, which lets a cut-off title be scrolled.

So: an alpha fade at an element's edge, without a scroller (which edge, its length, an inset before the edge, and a band across the other axis so that only part of the edge fades), and for a text that is cut off, a fade at its end in place of the ellipsis.

It is an alpha fade of the content, as the scroll fade is, so it is right over a translucent material.

## Done when

- [ ] A short proposal of the classes and props, read by the coordinator before the build (names without anything of the renderer)
- [ ] The edge fade on any element and the fade for a cut-off text, in core, the style system and the backend; the renderer's part as a patch file for the coordinator to push to the fork
- [ ] Checks: pictures over an opaque and a translucent ground, right-to-left, a text that fits (no fade) and one that does not; cost stated
- [ ] The two rounds' stand-ins replaced once it is on main

## Log

- 2026-12-21T09:38Z started
- 2026-12-21T09:38Z Proposal (framework agent), for the coordinator's reading before the build. Branch kit/t315-edge-fade from main.
  - What the renderer has today, read in the fork at the pin (3c837460):
  - The scroll fade is not the only soft alpha clip. Any element can carry a soft clip with a fade width per side (clip_fade, and a linear twin). It is applied per drawn piece (each glyph run, each box) by the same clip maths as the scroll fade, with no offscreen layer, so it is right over a translucent material and costs about what a plain clip does. The notifications agent's reading (scrollers only) is not right.
  - It lacks two things the edge fade needs: an inset before the edge (clear between), and a band so that only part of an edge fades.
  - Cut-off text: the renderer has a one-line fade truncation. It fades only when the text overflows, at the end of the paragraph's own direction (the start for right-to-left), 1.5 em by default, again per glyph. It has no fade for a clamped multi-line text: a line clamp turns it off.
  - (a) The edge fade on any element. Classes, logical so right-to-left mirrors:
  - edge-fade-s-N, edge-fade-e-N, edge-fade-t-N, edge-fade-b-N: the fade's length at that edge (spacing values or [24px]); edge-fade-N for all four.
  - edge-fade-inset-e-N (and -s, -t, -b): how far before the edge the fade ends, clear between (the controls' room).
  - edge-fade-band-e-b-N: on that edge, only a band N long fades, measured from the cross axis's bottom (-t- from its top; for the t and b edges, -s- and -e-). The notification case: edge-fade-e-6 edge-fade-inset-e-[60px] edge-fade-band-e-b-5.
  - edge-fade-none.
  - Inline: edge_fade_s/e/t/b, edge_fade_inset_s/e/t/b, edge_fade_band_s/e/t/b with edge_fade_band_from_* (start or end), beside the scroll fade's fade_* fields.
  - The curve is the scroll fade's ease-in-out (the soft clip's eased ramp).
  - (b) A cut-off text that fades at its end in place of the ellipsis:
  - truncate-fade: one line, fades only when cut off, at the end of the text's own direction (the start for right-to-left), 1.5 em; truncate-fade-N for its length.
  - With line-clamp-N, only the last visible line fades, and only when lines were cut.
  - Inline: truncate: "fade" beside true and false, and truncate_fade for the length. It works with lines (line-clamp).
  - What the fork needs, one patch file under kit/patches/rune/proposed/ for you to read:
  - 1. An inset per side for the soft clip: the clip's rectangle drawn in from the element's box by that much on that side.
  - 2. A band per side: the side's fade and inset apply only to pieces drawn within the band, judged by each piece's rectangle on the other axis. That decision is made when the pieces are built (once per layout), not in the shader. It is exact for text lines and rows, the cases at hand. A single drawn box straddling the band's edge is faded whole or not at all, which I will state in the docs.
  - 3. The fade truncation on the last visible line of a clamped text, the line clamp keeping its cut with no ellipsis.
  - No shader changes, so the software painter needs no change of its own; the cost check will say whether that holds.
  - Open choices: none, unless you prefer the band named another way. I go on with this in ten minutes without an answer.
