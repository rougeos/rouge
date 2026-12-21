---
id: T315
title: Framework: an edge fade on any element, and a fade for cut-off text
status: in-progress
owner: framework agent
area: kit
created: 2026-12-21
updated: 2026-12-21T09:34Z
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
