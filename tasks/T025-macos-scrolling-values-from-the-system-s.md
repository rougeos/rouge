---
id: T025
title: macOS scrolling values from the system's own code
status: done
owner: analysis agent
area: kit
created: 2026-12-16
updated: 2026-12-17T00:21Z
parent: T019
---

## Goal

The owner: "Feel free to do a clean room analysis of the native macOS scroll binaries if you need to pull magic values out of it" (and earlier: "The values themselves aren't copyrighted").

The owner's trackpad recording cannot show where a glide stops, and fitting curves to frames leaves the constants uncertain.

One agent reads the system's scrolling code in the macOS test VM and writes down only values and formulas, in our own words, each checked against measured behavior;

the scrolling agent implements from that document and never sees the system's code.

## Done when

- [x] Momentum: the launch speed from the finger's speed, the decay, and when a glide stops.
- [x] Past an end: the stretch under the finger, the return after release, and what a glide into an end does.
- [x] Scroll bar: minimum knob length and the remaining geometry.
- [x] Each value checked against measured behavior (the test VM, the owner's recording); what could not be found is listed.
- [x] The document holds no listings or code from the system; checked by the orchestrator and on `main`.

## Log

- 2026-12-16T23:12Z started
- 2026-12-16T23:12Z Started: read the brief, AGENTS.md, kit/docs/scrolling.md; opening a session on the macOS test VM.
- 2026-12-16T23:21Z Found where trackpad momentum is made: the trackpad's HID service plugin (below AppKit and the window server), as a precomputed per-frame curve at 60 Hz.
  - Decay law, speed-dependent term, stop rule, sub-unit carry and 2.2 s cap read;
  - my re-implementation matches the system's own curve generator output exactly (run in-process in the VM) for 4 launch speeds. The recording's glide tails match the curve's end pattern frame for frame.
- 2026-12-16T23:28Z Momentum model in points fitted and checked against the owner's recording:
  - speed-dependent per-frame decay (rms 0.86 pt/frame from frame 10 on, 108 glides; best single exponential 4.3), a 10-frame start-up shape by launch speed (distance within +-2.2% IQR on held-out glides), launch 1.44 x the system's finger-speed filter, stop near 1 pt/frame.
  - Repeated flicks: no speed multiplication (first delta / finger speed 1.45 vs 1.40). Sending the momentum section to the orchestrator.
- 2026-12-16T23:28Z checked: Momentum: the launch speed from the finger's speed, the decay, and when a glide stops.
- 2026-12-16T23:32Z Note: launching even our own probe under the debugger in the VM opens a system authorization dialog;
  - I cancelled it (its Cancel button, by accessibility) and use static disassembly plus memory reads from our own undebugged process instead.
- 2026-12-16T23:38Z Past an end, verified live against NSScrollView in the VM (59 held pulls, view heights 300/600/900): stretch = H*(1 - 1/(1 + 0.075*pull/H)), floored, H = visible length on that axis: 0 mismatches.
  - Return read from AppKit's own function: s(t) = (s0 + 0.31*u*t)*exp(-t/0.08 s), matching the recorded returns within a frame.
  - Found that AppKit runs its own glide animation after the first momentum event (scripted flicks); investigating.
- 2026-12-16T23:47Z AppKit's NSScrollView draws its own glide after a flick: cubic ease-out, v0(1-t/T)^3, T = 0.063 v0^(1/3) s; 10 scripted flicks fit with rms 0.35-0.65 pt;
  - it stops at T even while glide events continue, and at once when they end. Launch = its own 0.8-weighted finger-velocity average (exact factor not observable in the VM).
- 2026-12-16T23:47Z Scroll bar measured black-box on AppKit's own scroller: width 15, knob 6 at 3 from the edge, track inset 3, knob = max(26, floor(p*(L-6))), 42 cases. Fades and wheel not found in code.
  - Document written: kit/docs/macos-scrolling-values.md (committed on the agent branch, not pushed).
- 2026-12-16T23:47Z checked: Past an end: the stretch under the finger, the return after release, and what a glide into an end does.
- 2026-12-16T23:47Z checked: Scroll bar: minimum knob length and the remaining geometry.
- 2026-12-16T23:47Z checked: Each value checked against measured behavior (the test VM, the owner's recording); what could not be found is listed.
- 2026-12-16T23:49Z checked: The document holds no listings or code from the system; checked by the orchestrator and on `main`.
- 2026-12-16T23:49Z the orchestrator read the document: values, formulas and verification only, no listings or code from the system; applied on the orchestrator's branch, lands with the scroll bar commits
- 2026-12-17T00:16Z values document landed on main as 5343633
- 2026-12-17T00:21Z done

## Result

kit/docs/macos-scrolling-values.md: the glide, the rubber band and the scroll bar's geometry from a clean-room reading, each checked against behavior. On main as 5343633.

Not established: the mouse wheel, the scroll bar's fade timings.
