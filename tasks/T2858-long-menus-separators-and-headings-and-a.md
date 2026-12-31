---
id: T2858
title: Long menus: separators and headings, and a surface as tall as its list
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T03:59Z
parent: T1543
---

## Goal

Two things left from the long menus.

- **Separators and headings.** A long menu that has them may still jump a page when an arrow key or a typed name goes past the end of what is seen. It is read from the renderer's code (`resolve_snap_reveal_hit`), not seen. The repair there would be to take the first resting place that still shows the row.
- **The height of a menu in a surface of its own.** The surface is as tall as the screen allows, while the list in it ends on a whole row. So there is a see-through band under it, and its first frame may show the taller list.

## Done when

- [ ] A long menu with separators and headings is driven by the arrows and by typing, in a check, and never jumps a page
- [ ] The surface is as tall as what is drawn, from the first frame, by a check of the frames
- [ ] A press just under a long menu goes to what is seen there
