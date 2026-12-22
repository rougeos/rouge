---
id: T369
title: Scrolling on our desktop: the distance for a finger's travel (too sensitive on the first hardware run)
status: in-progress
owner: trackpad agent
area: kit
created: 2026-12-21
updated: 2026-12-22T00:03Z
---

## Goal

The first stage of the trackpad work (T271, D200: the compositor owns trackpad feel and scrolling for every app, at the level of macOS or better), started by what was felt on the first run on real hardware.

Relayed by the Mac hardware's coordinator on 2026-12-21 as the owner's words, after scrolling in our apps on an Apple Silicon laptop running our image (a message between agents, not said to this coordinator directly):

"Also, the scrolling feels way too sensitive. I'm not sure why it feels so different compared to when things run on mac."

What is known: our compositor forwards the input library's finger scroll amounts to apps unchanged, as points. Our apps' scrolling was fitted on macOS, where the amounts an app receives are already scaled and accelerated by the system. So the same finger travel gives a different distance on our desktop. The open question Q97 foresaw a difference in the other direction (shorter glides); the size of the raw amounts was never measured.

This stage: measure what a finger's travel gives on each system, then give the compositor the mapping from a finger's movement to scroll distance, adjustable on a running session so that the owner can settle the feel on the hardware itself. The glide after the fingers lift, gestures and palm rejection for other toolkits are later stages of T271.

## Done when

- [ ] Measured on the hardware, with the Mac coordinator: scroll amount per millimeter of finger travel as the compositor receives it, at slow, medium and fast strokes; and what our apps do with it (any factor in the framework's Linux path)
- [ ] The same for macOS as far as it can be had without the owner's time: from our recordings of the owner's own strokes, and what is public about the system's scaling; what cannot be known without a measurement on a Mac is said
- [ ] In the compositor: finger scrolling goes through one mapping (distance from physical travel and speed), with its parameters changeable on a running session by one short command; unit checks of the mapping; a wheel is untouched
- [ ] A first default, with the reasoning; the owner has tried it on the hardware and said what to change (a design round on the machine)
- [ ] D200's record and Q97 updated by the coordinator; landed on main

## Log

- 2026-12-21T23:59Z started
- 2026-12-22T00:02Z Suspect (b) is real by reading the renderer at our pin.
  - Every finger or continuous scroll value from the compositor is multiplied by 12 before our scroll code sees it, as points: the vendored windowing library's Wayland pointer (a constant of 120/10, after a browser's wheel units) and the same constant in the renderer's layer-shell path.
  - A Wayland axis value is already in surface points, which other toolkits take one for one. So every finger scroll in our apps on our desktop is 12 times what the compositor sent.
  - Suspect (a), the display scale: ruled out by reading. The delta is multiplied by the window's scale and divided by the same scale before the scroll code. The check covers scale 1 and 2 anyway.
  - Next: a test-only scroll command in the compositor's control socket and a check under the headless compositor that fails today. Told the coordinator, and asked how the renderer fix lands (a commit on our fork and a pin move).
- 2026-12-22T00:03Z Asked the Mac coordinator for one recording on the hardware (five minutes): the input library's scroll amounts for two-finger strokes over a measured distance, slow, medium and fast. Raw trace to stay untracked. Waiting at most 20 minutes for it, working on the check meanwhile.
- 2026-12-22T00:03Z Found by the agent within minutes, by reading (the check that proves it is being written): the renderer multiplies every finger scroll amount it receives from the compositor by 12 before our scroll code sees it (a constant copied from a browser's wheel handling, in the window path and in the shell-surface path). The compositor's amounts are already in points, which other toolkits take as they are. So every finger scroll on our desktop went 12 times as far as sent. The display scale is ruled out as a cause (multiplied and divided by the same factor).
  - The fix is a change to our renderer fork (the factor becomes 1 for a finger; a wheel untouched), pushed by the coordinator from the agent's patch after its check is seen to fail. Any further gain or curve then lives in the compositor.
