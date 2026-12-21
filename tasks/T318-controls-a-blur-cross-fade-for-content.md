---
id: T318
title: Controls: a blur cross-fade for content that changes
status: in-progress
owner: cross-fade agent
area: kit
created: 2026-12-21
updated: 2026-12-21T09:40Z
---

## Goal

The owner, 2026-12-21, in the now-playing prototype's thread (T313), about a title that blur-fades out while the new one blur-fades in, in place:

"The blurcrossfade is a good effect, we should have a standard control for this, other than animated number."

A component of the library that shows its content and, when the content changes, lets the old leave and the new arrive in the same place with the blur fade (D-blur: the framework's blur fade, on main), without the layout around it jumping. For a text (a title, a status line, a label whose words change) and for any element (an icon, an artwork).

Designed with the owner in a round (kit/docs/design-rounds.md), then checked and landed.

## Done when

- [ ] A proposal of the component's name and props in the log, read by the coordinator
- [ ] The component with a canvas entry: a text that changes, an icon, an element of another size (how the size change is handled), fast changes (bounded, ends on the latest), reduced motion
- [ ] The first iteration in the owner's inbox with the focused canvas; the owner's remarks answered; the design said right
- [ ] Only then: checks, a run, landing; the now-playing prototype and the animated number's entry use it where they hand-rolled it
