---
id: T283
title: Controls: the animated number
status: in-progress
owner: animated number agent
area: kit
created: 2026-12-21
updated: 2026-12-21T02:56Z
---

## Goal

Owner, 2026-12-21 (T177, D201), on the lively pieces (group 5 of kit/docs/proposals/controls-inventory.md): 'Let us start with just the animated numbers.' A number whose digits move when it changes, as when counting down a time; an allowed exception to the motion rules for this one piece.

## Done when

- [ ] An animated number in the library: digits that roll when the value changes, steady width where it must be, reduced motion honored
- [ ] Canvas entries (a countdown, a counter, a price), checks and docs
- [ ] Shown to the owner in the canvas before it is called done

## Log

- 2026-12-21T02:45Z started
- 2026-12-21T02:48Z Read the framework's motion: the core has enter/exit presence (fade, scale, 16 pt slides, horizontal push, blur), per-element springs and tweens, and layout flow; the renderer has an exact counter roll (old glyph out by its height, new one in, never overlapping) that the core does not expose; reduced motion is applied by the renderer itself (presence becomes a short fade) and is not exposed to the interface or to tests. Asked the coordinator before touching the core: expose enter-roll-up/down and exit-roll-up/down, and a test-only inspect op for reduced motion.
- 2026-12-21T02:56Z Coordinator approved two core additions, each its own commit on kit/t283-animated-number: the roll (enter-roll-up/down, exit-roll-up/down) and a parent style child_exit (exit-children-roll-up/down: how the children a batch removes leave, since an element otherwise leaves with the exit it had when last drawn, so a digit could not leave the way a reversed change goes); and a test-only inspect op reduced_motion. Remote run 20261221-025311-0049: core and resolver tests pass, backend compiles, style conformance 706/706 lines and 71 components equal.
