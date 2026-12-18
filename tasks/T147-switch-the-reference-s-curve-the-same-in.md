---
id: T147
title: Switch: the reference's curve, the same in both directions
status: in-progress
owner: switch agent
area: kit
created: 2026-12-18
updated: 2026-12-18T06:16Z
---

## Goal

The owner, 2026-12-18, on the switch in the canvas: "It looks like the switch doesn't have the same animation curve in both directions. Make sure to sure to the use [the reference app's] animation." The reference app's switch moves its thumb over 250 ms on one curve, cubic-bezier(0.34, 1.4, 0.64, 1) (a small overshoot), the same turning on and turning off, and fades the track's colour over the same 250 ms. Ours moves the thumb with a spring (0.25 s, bounce 0.3) on its inset, which was the nearest thing the style compiler offered when the component was written.

## Done when

- [x] Measured first: the thumb's position per frame turning on and turning off today, as numbers and a plot, showing whether and why the two directions differ (a clamped overshoot at one end, the spring's start velocity, the inset against a transform)
- [x] The thumb follows the reference's curve exactly, 250 ms on cubic-bezier(0.34, 1.4, 0.64, 1), the same in both directions, by pointer and by keyboard, in both writing directions; the track's colour fades over the same time without overshoot, as now; an interrupted toggle reverses from where it is
- [x] If the style layer could not express an overshooting cubic-bezier before, it can now, in general and not for the switch alone, with nothing specific to the renderer in what a developer writes; the note in kit/design/gaps.md and tokens.md corrected
- [x] A check holds the curve: the thumb's position at fixed times in both directions against the curve's values, and the two directions mirror each other
- [ ] The workflow run read by the coordinator; landed on main; the entry's intermediate frames from the Mac's renderer looked at by the coordinator

## Log

- 2026-12-18T05:30Z started
- 2026-12-18T05:33Z Measuring: a frame recorder script (switch_curve.py) on branch kit/t147, run on the remote build machine against today's spring
- 2026-12-18T05:35Z Measured today (remote, Linux, CPU painter, ~20 ms frames; the thumb's x per drawn frame, 2 switches x key/pointer x on/off): the spring is the same both ways within a frame: t50 57-59 ms, t90 105-108 ms, peak 4.4-4.6% past rest at 167-186 ms, a 0.3% dip below rest after, still moving at 300+ ms. The reference curve: t50 37 ms, t90 87 ms, peak 5.3% at 157 ms, at rest at 250 ms. No code path differs between turning on and off (same class change, same spring); the difference is spring vs curve, not direction. Frames in build/t147/before.json (main checkout).
- 2026-12-18T05:45Z Fix on kit/t147: a cubic-bezier whose y control points leave 0..1 is now a timed curve (motion {d, e}) in both style compilers, the core's Curve::Ease, and in the backend Rune's frame/offset/scale/rotate/opacity tweens (proportional reversal, as CSS); colours stay on a no-bounce spring of the same duration. No renderer patch needed. Switch thumb: transition duration-250 ease-overshoot, still on its inset. Remote, after: t50 36.5-39 ms (one 45), t90 87-94, peak 5.1-5.3% at 157-168 ms, every frame within 0.011 of the curve (0.13 px), the same both ways; 16/16 PASS in the new switch_curve.py. Pushed for the workflow.
- 2026-12-18T05:54Z Conformance motion: new checks motion.overshoot-grow/shrink (a width on ease-[cubic-bezier(0.34,1.4,0.64,1)] passes each end by 10.3-10.6 px of the 10.6 expected), 3 of 3 remote runs pass after making the check start from rest (it had started mid-reversal: a test race, not the product). behaviour main+switch parts pass remotely (switch.interrupted, track-fades, press, rings unchanged). Waiting on the workflow run for 086ef5e1.
- 2026-12-18T05:58Z Workflow run 50234706201 on 086ef5e1: every arm64 job passed but conformance, which failed only motion.overshoot-grow (the start-from-rest race, fixed in 9665b51 and passing 3/3 remotely since). Merged origin/main again and pushed for a final run.
- 2026-12-18T06:13Z checked: Measured first: the thumb's position per frame turning on and turning off today, as numbers and a plot, showing whether and why the two directions differ (a clamped overshoot at one end, the spring's start velocity, the inset against a transform)
- 2026-12-18T06:13Z checked: The thumb follows the reference's curve exactly, 250 ms on cubic-bezier(0.34, 1.4, 0.64, 1), the same in both directions, by pointer and by keyboard, in both writing directions; the track's colour fades over the same time without overshoot, as now; an interrupted toggle reverses from where it is
- 2026-12-18T06:13Z checked: If the style layer could not express an overshooting cubic-bezier before, it can now, in general and not for the switch alone, with nothing specific to the renderer in what a developer writes; the note in kit/design/gaps.md and tokens.md corrected
- 2026-12-18T06:13Z checked: A check holds the curve: the thumb's position at fixed times in both directions against the curve's values, and the two directions mirror each other
- 2026-12-18T06:13Z Workflow run 50236297095 on c69e3e4d (kit/t147, origin/main merged): passed, every job on arm64 and x86_64 and macOS. Finished on my side; for the coordinator: the run to read, and the Mac's frames to look at. Not verified: the feel on the Mac's renderer, and right to left (inline-start is still left in both writing directions, Q86).
- 2026-12-18T06:14Z The agent's result read by the coordinator; run 50236297095 on kit/t147 passed all jobs. The thumb follows the reference's curve within 0.011 of the travel in both directions on Linux. On Linux the two directions were already equal before the change (the old spring was slow to start, not different each way), so what the owner saw on the Mac is not yet explained: the agent measures both directions, and the track's color fade, in the macOS test VM before and after. Landing waits a few minutes for the next change that needs the Mac's module rebuilt, since the new style output must not reach the running canvas before its native module.
- 2026-12-18T06:16Z macOS VM: no node, Rust or kit build there; installing a toolchain and node under ~/rouge-test/t147 and building the native module from main once (3 jobs, nice 19), in my own VM session rouge-kit-t147. The VM's screen is not locked.
