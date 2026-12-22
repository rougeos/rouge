---
id: T469
title: Scrolling: with Reduce Motion on, should a list still glide after a flick?
status: in-progress
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T13:54Z
---

## Goal

Found while fixing the macOS flick (T457): with the system's Reduce Motion setting on, a list of ours stops dead when the fingers lift, on every platform. That is the renderer's design, which we kept without deciding it.

As far as the agent knows, macOS's own lists still glide with Reduce Motion on: the setting removes animations the system starts, not the movement a person's own gesture gives.

Nothing was changed. The hosted macOS runner has the setting on, which is how it was found.

## Choice

With Reduce Motion on, should a list still glide after a flick?

Today it stops dead when the fingers lift. That is the renderer's design, which we never decided. macOS's own lists appear to keep gliding with the setting on.

1. Glide as usual: the glide is the person's own gesture, not an animation we start (my lean)
2. Keep today's: stop at the lift when Reduce Motion is on
3. Glide, but shorter

Lean: 1

## Answer

- 2026-12-22T13:54Z option 1: Glide as usual: the glide is the person's own gesture, not an animation we start (my lean)

## Done when

- [x] The owner has said whether a list glides after a flick when Reduce Motion is on.
- [ ] The behavior matches the answer on Linux and macOS, with a check; kit/docs/scrolling.md says it.

## Log

- 2026-12-22T11:17Z asked: With Reduce Motion on, should a list still glide after a flick? Today it stops dead when the fingers lift. That is the renderer's design, which we never decided. macOS's own lists appear to keep gliding with the setting on. (1: Glide as usual: the glide is the person's own gesture, not an animation we start (my lean); 2: Keep today's: stop at the lift when Reduce Motion is on; 3: Glide, but shorter)
- 2026-12-22T13:54Z answered: option 1 (Glide as usual: the glide is the person's own gesture, not an animation we start (my lean))
- 2026-12-22T13:54Z checked: The owner has said whether a list glides after a flick when Reduce Motion is on.
- 2026-12-22T13:54Z The owner answered, 2026-12-22T13:54Z: option 1, "Glide as usual: the glide is the person's own gesture, not an animation we start".
  - So a list glides after a flick with Reduce Motion on, on Linux and macOS. What Reduce Motion still removes is unchanged: the animations we start ourselves (a scroll to a position asked by code, a spring back that is not the person's own, entrance and exit motion).
  - Given to the scroll agent (who found it in T457), after its current run is read: find whether the stop is in the renderer or in our backend, change it there (a renderer change as a proposed patch for the coordinator to push), with a check on both platforms and the line in kit/docs/scrolling.md.
- 2026-12-22T13:54Z started
