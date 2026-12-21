---
id: T183
title: Window animations: controls for the opacity's curve and timing
status: done
owner: window fade agent
area: kit
created: 2026-12-18
updated: 2026-12-18T11:41Z
parent: T146
---

## Goal

The owner, 2026-12-18, after trying the window animations page: "There are some configurations that I like of the window entrance, but I need more control over the opacity curve and timing to nail the feel."

Today the window's opacity is a spring whose duration is a fixed share of the movement's (0.3, 0.7, 0.9 or 1, by kind) from a fixed start (0, or 0.4 for the stretch); the page offers no control of it.

Wanted: the opacity's curve and timing set from the page, separately for opening and closing, with everything else on the page as it is.

## Done when

- [x] Opening and closing each have opacity controls: the start value (the end value when closing), a delay before the fade starts, the fade's own duration, and its curve (today's spring, linear, ease in, ease out, ease in and out, and a custom curve with two control points);
  - untouched, every kind looks exactly as today
- [x] A small plot of opacity against time beside the movement's progress, for the current settings; slow motion, the scrubber, the turn back midway and reduced motion all honor the new settings
- [x] A line of text with the current settings in full, which the owner can select and send, and which the coordinator can read from the running canvas; a way to set them back to the kind's defaults
- [x] Checks: at held points the opacity is the curve's value; the defaults unchanged; the page's labels fit; what the framework lacks to express these curves outside this page said in the report
- [ ] The workflow run read by the coordinator; landed on main; looked at from the Mac's renderer

## Log

- 2026-12-18T09:24Z started
- 2026-12-18T09:26Z Branch kit/t183 from origin/main. Read the page, motion.ts and window-motion.mjs.
  - Starting a baseline on the remote machine at main: every kind's plans and held poses as JSON, and the held frames of every animation (window-motion.mjs --pictures), hashed, to compare after the change.
- 2026-12-18T09:30Z Baseline at main (remote run 20261218-092659-8627): the plans and held poses of every kind, origin, reduced motion and slow motion hashed (one JSON);
  - 144 held frames of window-motion.mjs --pictures hashed. Kept under build/t183/ to compare after the change.
- 2026-12-18T09:36Z Built: motion.ts gains Fade (start or end value, delay, duration, curve, custom points), plan() applies it (the renderer's spring when spring with no delay, else a stepped fade the page drives like the stretch), describe() for the settings line;
  - opacityControls.tsx (both sides' panels with a plot); knobs openFade and closeFade.
  - First remote checks: typecheck and unit tests pass; the held poses of every kind hash the same as main's.
  - One fix: basis-0 is not supported by the style compiler (the page failed to load); now w-0 with grow.
- 2026-12-18T09:47Z Remote run 20261218-093647-a22b at 88982c99:
  - every check of the windows part passes,
  - the new ones included (opacity-untouched: 40 held frames of every kind draw today's opacity and scale; opacity-held on linear, ease-out and custom curves with delays, opening and closing; opacity-slow-delay; opacity-turn-back; labels-opacity light and dark, 29 rows).
  - Plans and held poses hash the same as main's.
  - Of the 144 held pictures, 11 differ in hash from main's: a second run of main is queued on the remote machine (both slots busy) to see whether main differs from itself.
- 2026-12-18T09:59Z Held pictures, main against itself: identical (remote runs 20261218-092659-8627 and -094042-fd80). Branch against main, same run and machine (20261218-095451-8c03): 133 of 144 identical;
  - 11 differ by one level in 255 on 1 to 8 pixels each, all inside the menu bar's or the dock's translucent material (a backdrop blur), none in the window.
  - Checking whether the page's new height (980 to 1180 pt, for the opacity panels) is the cause.
- 2026-12-18T10:02Z Cause found: with the entry's height put back to 980 pt in a scratch run (20261218-095906-541f), all 144 held pictures are bit-identical to main's.
  - The one-level differences come from the stage's size (the backdrop blur of the menu bar and dock depends on it), not from how the window is drawn.
  - The page keeps 1180 pt: the opacity panels need the room.
- 2026-12-18T10:03Z Pictures of the panels and plots in build/t183/shots (remote run 20261218-100246-11da). Pushed caccf0a8 without the skip mark: the workflow run to land on.
- 2026-12-18T10:05Z Workflow run 50272114982 on caccf0a8 started (arm64, 7 jobs).
- 2026-12-18T10:22Z Workflow run 50272114982 on caccf0a8: green (arm64, every job).
  - But shard 2 took 12m47s against 9m05s on main's last green run, now longer than conformance (9m31s): the new window checks lengthen the run by about 3.5 minutes.
  - Measuring the windows part on the remote machine and trimming it before asking for landing.
- 2026-12-18T10:27Z Trimmed (remote timing): the labels checked once, with every opacity row shown (29 rows, light and dark); untouched frames at two held points of each kind and side (20; the unit tests hold all four);
  - three held points per curve; the plot's level stretches drawn as one element.
  - The new checks went from about 112 s to 59 s on the remote machine. Pushed 5c3d3d57 without the skip mark for a new workflow run.
- 2026-12-18T10:29Z What the framework lacks for an app to express these fades without stepping (for the report): (1) the core already plays any cubic curve exactly for a change (Curve::Ease in crates/core/src/motion.rs), but the style compiler gives it only to curves that overshoot;
  - ease-out and ease-in-out become springs and linear and ease-in are refused (springForEase and timedEase in packages/style/src/resolve.mjs).
  - (2) No delay anywhere: transition-delay is refused and a curve has no delay field.
  - (3) No prop for a curve computed at run time: the element prop takes only a spring [duration, bounce], and a class cannot be built from pieces.
- 2026-12-18T10:42Z Workflow run 50276073467 on 5c3d3d57: passed, every arm64 job (behaviour-2 10m18s, behaviour-1 10m19s, conformance 9m37s; shard 2 was 12m47s before the trim, 9m05s on main's last green run).
  - Ready for the coordinator: branch kit/t183. Pictures of the panels and plots were made on the remote machine (build/t183/shots in the agent's worktree).
  - Not judged: how the motion feels; nothing was run on the Mac.
- 2026-12-18T10:42Z checked: Opening and closing each have opacity controls: the start value (the end value when closing), a delay before the fade starts, the fade's own duration, and its curve (today's spring, linear, ease in, ease out, ease in and out, and a custom curve with two control points);
  - untouched, every kind looks exactly as today
- 2026-12-18T10:43Z checked: A small plot of opacity against time beside the movement's progress, for the current settings; slow motion, the scrubber, the turn back midway and reduced motion all honor the new settings
- 2026-12-18T10:43Z checked: A line of text with the current settings in full, which the owner can select and send, and which the coordinator can read from the running canvas;
  - a way to set them back to the kind's defaults
- 2026-12-18T10:43Z checked: Checks: at held points the opacity is the curve's value; the defaults unchanged; the page's labels fit; what the framework lacks to express these curves outside this page said in the report
- 2026-12-18T10:44Z Landed on main as ce497170 (run 50276073467 read: arm64 green; the merged tree type-checks).
  - Looked at on the Mac's renderer by the coordinator: the two opacity panels with their plots under the desktop, the settings line under them;
  - the plots picture with a linear delayed opening and a custom closing curve read. The motion itself is the owner's to judge.
  - For the core, from the agent: exact curves and a delay for a change are refused by the style compiler today; an app would need them to do this without stepping.
- 2026-12-18T11:41Z done

## Result

Landed as ce497170: the window animations page controls the fade's start, delay, duration and curve. The feel is the owner's to judge.

Main's run 50282002598 on bd9d6227 read by the coordinator: all 12 jobs green, arm64 and x86_64 (build, unit and pictures, conformance, both behaviour shards) and the macOS compile.
