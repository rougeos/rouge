---
id: T469
title: Scrolling: with Reduce Motion on, should a list still glide after a flick?
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T11:17Z
blocked: waiting for the owner's answer
waiting: the owner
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

## Done when

- [ ] The owner has said whether a list glides after a flick when Reduce Motion is on.
- [ ] The behavior matches the answer on Linux and macOS, with a check; kit/docs/scrolling.md says it.

## Log

- 2026-12-22T11:17Z asked: With Reduce Motion on, should a list still glide after a flick? Today it stops dead when the fingers lift. That is the renderer's design, which we never decided. macOS's own lists appear to keep gliding with the setting on. (1: Glide as usual: the glide is the person's own gesture, not an animation we start (my lean); 2: Keep today's: stop at the lift when Reduce Motion is on; 3: Glide, but shorter)
