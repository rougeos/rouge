---
id: T025
title: macOS scrolling values from the system's own code
status: in-progress
owner: analysis agent
area: kit
created: 2026-12-16
updated: 2026-12-16T23:32Z
parent: T019
---

## Goal

The owner: "Feel free to do a clean room analysis of the native macOS scroll binaries if you need to pull magic values out of it" (and earlier: "The values themselves aren't copyrighted"). The owner's trackpad recording cannot show where a glide stops, and fitting curves to frames leaves the constants uncertain. One agent reads the system's scrolling code in the macOS test VM and writes down only values and formulas, in our own words, each checked against measured behavior; the scrolling agent implements from that document and never sees the system's code.

## Done when

- [x] Momentum: the launch speed from the finger's speed, the decay, and when a glide stops.
- [ ] Past an end: the stretch under the finger, the return after release, and what a glide into an end does.
- [ ] Scroll bar: minimum knob length and the remaining geometry.
- [ ] Each value checked against measured behavior (the test VM, the owner's recording); what could not be found is listed.
- [ ] The document holds no listings or code from the system; checked by the orchestrator and on `main`.

## Log

- 2026-12-16T23:12Z started
- 2026-12-16T23:12Z Started: read the brief, AGENTS.md, kit/docs/scrolling.md; opening a session on the macOS test VM.
- 2026-12-16T23:21Z Found where trackpad momentum is made: the trackpad's HID service plugin (below AppKit and the window server), as a precomputed per-frame curve at 60 Hz. Decay law, speed-dependent term, stop rule, sub-unit carry and 2.2 s cap read; my re-implementation matches the system's own curve generator output exactly (run in-process in the VM) for 4 launch speeds. The recording's glide tails match the curve's end pattern frame for frame.
- 2026-12-16T23:28Z Momentum model in points fitted and checked against the owner's recording: speed-dependent per-frame decay (rms 0.86 pt/frame from frame 10 on, 108 glides; best single exponential 4.3), a 10-frame start-up shape by launch speed (distance within +-2.2% IQR on held-out glides), launch 1.44 x the system's finger-speed filter, stop near 1 pt/frame. Repeated flicks: no speed multiplication (first delta / finger speed 1.45 vs 1.40). Sending the momentum section to the orchestrator.
- 2026-12-16T23:28Z checked: Momentum: the launch speed from the finger's speed, the decay, and when a glide stops.
- 2026-12-16T23:32Z Note: launching even our own probe under the debugger in the VM opens a system authorization dialog; I cancelled it (its Cancel button, by accessibility) and use static disassembly plus memory reads from our own undebugged process instead.
