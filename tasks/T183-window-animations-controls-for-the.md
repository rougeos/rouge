---
id: T183
title: Window animations: controls for the opacity's curve and timing
status: in-progress
owner: window fade agent
area: kit
created: 2026-12-18
updated: 2026-12-18T09:47Z
parent: T146
---

## Goal

The owner, 2026-12-18, after trying the window animations page: "There are some configurations that I like of the window entrance, but I need more control over the opacity curve and timing to nail the feel." Today the window's opacity is a spring whose duration is a fixed share of the movement's (0.3, 0.7, 0.9 or 1, by kind) from a fixed start (0, or 0.4 for the stretch); the page offers no control of it. Wanted: the opacity's curve and timing set from the page, separately for opening and closing, with everything else on the page as it is.

## Done when

- [ ] Opening and closing each have opacity controls: the start value (the end value when closing), a delay before the fade starts, the fade's own duration, and its curve (today's spring, linear, ease in, ease out, ease in and out, and a custom curve with two control points); untouched, every kind looks exactly as today
- [ ] A small plot of opacity against time beside the movement's progress, for the current settings; slow motion, the scrubber, the turn back midway and reduced motion all honor the new settings
- [ ] A line of text with the current settings in full, which the owner can select and send, and which the coordinator can read from the running canvas; a way to set them back to the kind's defaults
- [ ] Checks: at held points the opacity is the curve's value; the defaults unchanged; the page's labels fit; what the framework lacks to express these curves outside this page said in the report
- [ ] The workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T09:24Z started
- 2026-12-18T09:26Z Branch kit/t183 from origin/main. Read the page, motion.ts and window-motion.mjs. Starting a baseline on the remote machine at main: every kind's plans and held poses as JSON, and the held frames of every animation (window-motion.mjs --pictures), hashed, to compare after the change.
- 2026-12-18T09:30Z Baseline at main (remote run 20261218-092659-8627): the plans and held poses of every kind, origin, reduced motion and slow motion hashed (one JSON); 144 held frames of window-motion.mjs --pictures hashed. Kept under build/t183/ to compare after the change.
- 2026-12-18T09:36Z Built: motion.ts gains Fade (start or end value, delay, duration, curve, custom points), plan() applies it (the renderer's spring when spring with no delay, else a stepped fade the page drives like the stretch), describe() for the settings line; opacityControls.tsx (both sides' panels with a plot); knobs openFade and closeFade. First remote checks: typecheck and unit tests pass; the held poses of every kind hash the same as main's. One fix: basis-0 is not supported by the style compiler (the page failed to load); now w-0 with grow.
- 2026-12-18T09:47Z Remote run 20261218-093647-a22b at 88982c99: every check of the windows part passes, the new ones included (opacity-untouched: 40 held frames of every kind draw today's opacity and scale; opacity-held on linear, ease-out and custom curves with delays, opening and closing; opacity-slow-delay; opacity-turn-back; labels-opacity light and dark, 29 rows). Plans and held poses hash the same as main's. Of the 144 held pictures, 11 differ in hash from main's: a second run of main is queued on the remote machine (both slots busy) to see whether main differs from itself.
