---
id: T2869
title: Web view: gestures over a page are glitchy
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T09:16Z
parent: T2691
---

## Goal

Gestures over a web page feel as they do in the browser.

The owner, 2026-12-31T05:18Z, in T2691: "the gestures in chrome are glitchy, I'm not sure we're forwarding events correctly. That's a different problem though".

First step: a measurement. Record what the trackpad sends and what the page is given (phases, momentum, precise distances, pinch), on the Mac and on Linux, and compare the two.

## Done when

- [x] What the page is given is compared with what the trackpad sent, for a scroll, a throw, a sideways stroke and a pinch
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
- 2026-12-31T07:12Z Head 327490d23b of kit/t2869-page-gestures. Checks on hosted arm64: surface tests 19 of 19 (run 52914167602; red without the repair in run 52912819838), kit-web 104 and 25 passed, none failed.
  - The real-engine strokes test is UNJUDGED: on this runner the engine often does not start, it hits its 900 s limit, with my branch (run 52914167602) and without it on kit/joint-84 (run 52918928092) alike.
  - The full kit checks were not run.
  - Ready for the coordinator's review. A real trackpad still has to confirm the flick.
- 2026-12-31T07:12Z checked: What the page is given is compared with what the trackpad sent, for a scroll, a throw, a sideways stroke and a pinch
- 2026-12-31T07:13Z Read by the coordinator: the momentum after a flick is right. Before it joins the 85th build, the app has to send the two new kinds of movement only to a web engine that has said that it knows them, as the rule of that connection asks. Pinch comes next, as a piece of its own.
- 2026-12-31T07:15Z Owner confirmed on M1 Air Image 34 (2026-12-30): inertial scrolling does not work in the browser.
- 2026-12-31T07:17Z The owner's laptop runs Linux, where nothing makes a page glide yet: the repair so far is for macOS only. The glide on Linux goes first now, by an agent of its own on kit/t2869-linux-glide; pinch after it.
- 2026-12-31T07:24Z Linux glide: built on kit/t2869-linux-glide (c0da4f9645). Kit makes the momentum for a surface from the renderer's own tracker and glide curve. Unit tests and clippy running on hosted arm64 and x86_64.
- 2026-12-31T07:28Z Repaired after the coordinator's review: an engine built before this could not read the new momentum begin and end. An engine now says in its hello that it takes them; to any other they go as plain momentum, and no movement is lost. Head 7666970867.
  - New test (both kinds of engine) is red without the repair.
  - Hosted arm64 (run 52921852683) and x86_64 (run 52921865153): kit-web 105 and 25 passed, surface 19 of 19, none failed. The engine builds on x86_64 (that run shows as failed only because its last search for build errors found none).
  - Not tried against a real old engine.
- 2026-12-31T07:28Z The macOS glide is repaired so that an older web engine is never given what it does not know, read by the coordinator, and in the 85th build. Checked on both Linux processors: 105 and 25 tests of the web view, 19 of 19 of the surface. Not built on macOS since that repair: the build's own Mac job does it. The glide on Linux, which the owner's laptop needs, is the next piece and is under way.
- 2026-12-31T08:22Z Linux glide measured with the real engine (hosted, arm64 and x86_64). Before: 0 pt after the lift, for strokes of 48, 120 and 225 pt.
  - After: 107, 535 and 1575 pt after the lift. A list, same strokes: 107.3, 534.4 and 1575.6.
  - A touch, a press or a wheel click stops it. Unit tests, clippy and the web-view behaviour part are green on both processors, and the new checks are red with the glide taken out.
  - Head on kit/t2869-linux-glide: 48738942ea (the last commit only formats the test app). Not run: the kit workflow.
  - Seen on the base branch: kit/packages/web/test/app/webGestures.tsx line 38 fails the typecheck (TS2554).
- 2026-12-31T08:22Z The glide on Linux is read by the coordinator and joined to the 85th build. After a flick, a web page goes on as far as one of our lists does after the same stroke (107, 535 and 1575 points for three strokes, before: 0), with the real engine on both processors.
  - A new touch, a press, a key or another page stops it.
  - Not yet: a real trackpad, which the owner's laptop shows; the build on macOS, which is running now.
- 2026-12-31T09:16Z assigned: kit-coordinator
- 2026-12-31T09:16Z In the 85th desktop build, whose last whole runs on both processors are going now. It reaches main when they are green.
