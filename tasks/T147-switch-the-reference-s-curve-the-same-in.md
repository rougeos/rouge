---
id: T147
title: Switch: the reference's curve, the same in both directions
status: in-progress
owner: switch agent
area: kit
created: 2026-12-18
updated: 2026-12-18T05:35Z
---

## Goal

The owner, 2026-12-18, on the switch in the canvas: "It looks like the switch doesn't have the same animation curve in both directions. Make sure to sure to the use [the reference app's] animation." The reference app's switch moves its thumb over 250 ms on one curve, cubic-bezier(0.34, 1.4, 0.64, 1) (a small overshoot), the same turning on and turning off, and fades the track's colour over the same 250 ms. Ours moves the thumb with a spring (0.25 s, bounce 0.3) on its inset, which was the nearest thing the style compiler offered when the component was written.

## Done when

- [ ] Measured first: the thumb's position per frame turning on and turning off today, as numbers and a plot, showing whether and why the two directions differ (a clamped overshoot at one end, the spring's start velocity, the inset against a transform)
- [ ] The thumb follows the reference's curve exactly, 250 ms on cubic-bezier(0.34, 1.4, 0.64, 1), the same in both directions, by pointer and by keyboard, in both writing directions; the track's colour fades over the same time without overshoot, as now; an interrupted toggle reverses from where it is
- [ ] If the style layer could not express an overshooting cubic-bezier before, it can now, in general and not for the switch alone, with nothing specific to the renderer in what a developer writes; the note in kit/design/gaps.md and tokens.md corrected
- [ ] A check holds the curve: the thumb's position at fixed times in both directions against the curve's values, and the two directions mirror each other
- [ ] The workflow run read by the coordinator; landed on main; the entry's intermediate frames from the Mac's renderer looked at by the coordinator

## Log

- 2026-12-18T05:30Z started
- 2026-12-18T05:33Z Measuring: a frame recorder script (switch_curve.py) on branch kit/t147, run on the remote build machine against today's spring
- 2026-12-18T05:35Z Measured today (remote, Linux, CPU painter, ~20 ms frames; the thumb's x per drawn frame, 2 switches x key/pointer x on/off): the spring is the same both ways within a frame: t50 57-59 ms, t90 105-108 ms, peak 4.4-4.6% past rest at 167-186 ms, a 0.3% dip below rest after, still moving at 300+ ms. The reference curve: t50 37 ms, t90 87 ms, peak 5.3% at 157 ms, at rest at 250 ms. No code path differs between turning on and off (same class change, same spring); the difference is spring vs curve, not direction. Frames in build/t147/before.json (main checkout).
