---
id: T2869
title: Web view: gestures over a page are glitchy
status: in-progress
owner: t2869-page-gestures
area: kit
created: 2026-12-31
updated: 2026-12-31T06:13Z
parent: T2691
---

## Goal

Gestures over a web page feel as they do in the browser.

The owner, 2026-12-31T05:18Z, in T2691: "the gestures in chrome are glitchy, I'm not sure we're forwarding events correctly. That's a different problem though".

First step: a measurement. Record what the trackpad sends and what the page is given (phases, momentum, precise distances, pinch), on the Mac and on Linux, and compare the two.

## Done when

- [ ] What the page is given is compared with what the trackpad sent, for a scroll, a throw, a sideways stroke and a pinch
- [ ] Each difference found is repaired, with a check that is red without it
- [ ] The owner has tried it over a real page

## Log

- 2026-12-31T05:33Z started: Started with the measurement: what the trackpad sends, what the page is given, on the Mac and on Linux.
- 2026-12-31T05:39Z Read the path in code. Pinch is handled by nothing in the web view (no pinch handler on the surface), so a page never hears of it, on macOS or Linux. Momentum is given to the engine as 'moving' only: its begin and end are lost. No momentum at all is made for the page on Linux (still to check against a plain browser). Measuring next with a real engine.
- 2026-12-31T05:55Z Measured on the macOS test machine: real page in our web view and in Safari, the same scripted strokes (content points sent, page got).
  - Throw: sent 655 (240 by fingers, 415 by momentum). Safari's page 655, ours 240 in 9 wheel events: the momentum is lost whole. A throw stops dead as the fingers lift.
  - Throw then a touch: Safari 490, ours 240. Slow scroll 90 and sideways 200: the same in both.
  - Pinch: Safari zooms; our page is given nothing at all.
  - wheelDelta, the older property: Safari gives 3 times the delta, ours gives 0.
  - A stroke that changes direction: Safari holds one axis (moved 64 by 48), ours follows the fingers (98 by 30).
  - Cause of the throw: the kit drops the system's momentum for every window, for its own glide, which only its own lists get. Repairing that first.
- 2026-12-31T06:13Z Repaired on macOS: a flick over a web page now gets the system's momentum, with its start and end (branch kit/t2869-page-gestures).
  - Same strokes, same machine: throw 655 of 655 sent in 54 wheel events (before: 240 in 9; Safari: 655 in 53). Throw then touch 490 (before 240; Safari 490).
  - The deltas frame by frame match Safari's.
  - New surface test: fails without the repair, passes with it (19 of 19 in surface).
  - Linux: not repaired. No momentum comes from the system there; from code, not measured.
  - Next pieces: pinch (page given nothing; an untested draft is in the handoff folder), Linux momentum, wheelDelta 0, no hold of one axis.
