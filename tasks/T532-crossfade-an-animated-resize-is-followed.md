---
id: T532
title: CrossFade: an animated resize is followed by the boxes around it
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T15:36Z
---

## Goal

The owner, 2026-12-22, in the overlays round (T194): "I think there's something glitchy with the core crossblurfade control, or with our layout: when the title changes, it's width changes instantly instead of animating."

Found by that round's agent: the cross-fade control animates its own box to the new content's size, but the boxes around it (a scroll fade, the item, a centering box) take the new size at once, so what the person sees is a jump. In the prototype it was fixed by asking for motion on each box around it.

An app's author will hit this with any cross-fade whose size changes inside a row or a centered box. The control, or the layout, should make the animated size the one its ancestors follow, without each of them asking.

To find out first: whether the control can report its animated size as its layout size (so ancestors follow for free), what that costs per frame, and what it changes for the entries that exist.

## Done when

- [ ] The cause stated from the code, with the smallest example (a cross-fade in a centered row whose text changes width)
- [ ] A fix in the library, or a documented rule with a check, shown to the owner in a design round on that example
