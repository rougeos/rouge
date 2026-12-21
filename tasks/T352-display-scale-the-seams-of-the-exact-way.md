---
id: T352
title: Display scale: the seams of the exact way, the filter, and a way for the owner to switch
status: in-progress
owner: scale agent
area: kit
created: 2026-12-21
updated: 2026-12-21T14:07Z
---

## Goal

What the outside review of the display scale work (T292) left, and what the owner needs to compare the two ways fairly. None of it shows at whole scales, which are today's default.

- Seams in the exact way at 1.25, 1.5 and 1.75: a window's content and its frame round their far edges differently, so a line of one pixel opens or overlaps between a bar and its content, and between neighbors, depending on where the window sits.
- The filter used to enlarge a surface is chosen from the screen's scale alone, so a client drawing at 2 on a screen at 3 is enlarged with uneven pixels. It should be chosen for each surface.
- A bar piece can be read one pixel wider or narrower than its place at a half scale.
- In the shrink way, a window opened after the switch is told the screen's scale and not the one it is composed at, so it is softer than its neighbors.
- Comparing the two ways on the play image takes a line of code typed as root. A plain command, or buttons in the development strip, would let the owner switch scale and way.

## Done when

- [ ] Each of the four faults has a check, written first and seen to fail on both renderers, then its fix
- [ ] On the play image, the scale and the way are switched with one short command or from the strip, and the docs say how
- [ ] The owner has what is needed to compare the two ways on a real screen (T292's last item)
