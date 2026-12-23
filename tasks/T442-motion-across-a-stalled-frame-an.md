---
id: T442
title: Motion across a stalled frame: an entering element barely moves while a leaving one jumps to its end
status: in-progress
owner: t291-motion-round
area: kit
created: 2026-12-22
updated: 2026-12-23T23:12Z
---

## Goal

When the drawing stalls for more than about 100 ms in the middle of a roll of the animated number, the entering digit and the leaving digit do not agree on how much time passed: the entering one has moved about a third of the way the clock says, and the leaving one is charged the whole time at once in the next frame. For that frame and a few after it the place shows no ink: a blank digit.

Two captures, every frame recorded, on a loaded machine (T433's log):
- a stall of 112 ms: the entering digit is at 30% of its way with no ink 147 ms after its first frame; the leaving digit goes from 0.64 to gone in one frame.
- a stall of 170 ms: the entering digit at 26% of its way 215 ms after its first frame; the leaving digit drops from 0.685 to 0.034 in one frame.

It is not the control's hand-over, which T433 fixed. It is how motion's time is counted across a stalled frame, and it may touch every entering and leaving element, not only this control.

The first step is to find where the two clocks differ (our core or the renderer) before anything is changed.

## Done when

- [ ] It is named where an entering element's time and a leaving element's time are counted, and why they differ across a stalled frame.
- [ ] Both move by the same clock across a stall; a check with a stall made on purpose was seen to fail first.
- [ ] The animated number's burst check judges its stalled repetitions again, with no known failure left.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-23T23:11Z assigned: t291-motion-round
- 2026-12-23T23:12Z started
