---
id: D222
title: The touchpad is read by our own library from raw contacts, built in eight stages; other toolkits' scroll distance is to be made the same; tap to click is on by default
status: decided
date: 2026-12-22
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D284]
refines: [D200]
specs:
  - desktop/compositor/docs/proposals/touchpad.md
  - specs/kit-plan.md
---

# D222: Our own touchpad library, in eight stages

A touchpad is read by a library of our own, from the raw contacts the device reports, built in eight stages. The stock input library stays as the way back for each device. Two of the design's leans were changed by the owner: the scroll distance that differs between other toolkits is to be solved and not accepted, and tap to click is on by default.

**Status:** decided on 2026-12-22 by the owner, answering task T271. It refines [D200](D200-trackpad-and-scrolling-owned-by-the-compositor.md), which gave trackpad feel and scrolling to the compositor and left how it is built open.

## Context

D200 decided that pointer acceleration, scroll distance, the glide after the fingers lift, gestures and palm rejection are the compositor's, the same for every app, aiming at the feel of macOS or better. It recorded a library of our own as the owner's lean, in the owner's word "probably", and not as a decision.

The design that followed is `desktop/compositor/docs/proposals/touchpad.md`. Its main finding is that the stock input library never hands over the contacts: where each finger is, how large, how hard. So everything that is judged from contacts is out of reach while it reads the device: our own rules for palms and thumbs, the timing of a tap, the thresholds of a gesture, click strength, and a glide that stops exactly when a finger touches.

It also found that inside a session a touchpad is read by the stock library or by ours, whole. The two cannot share one device.

## Options considered

Three ways of building it, compared in the design's section 5:

- **(a) The stock input library, with our mapping and glide on top.** Small to build and to keep. The feel stops where the library's constants are: no contacts, so no palm, tap, gesture or force rules of our own.
- **(b) The ChromeOS gestures library, linked in.** Its rules are adjustable through properties and it gives a stop at the touch. It is a C++ dependency in our build, under BSD-3-Clause, tuned for other pads, and its structure is not ours to change.
- **(c) Our own library, from raw contacts.** Full control. The largest to build, and every touchpad we support is ours to tune and test; our palm rejection and taps start behind years of fixes in the stock library.

The glide, its stop, the protocol for our own apps, the settings and the measurement against macOS are the same work in all three.

## The decision

Option (c), with every stage of the design. The owner: "Go, with changes to the leans (say which); Go with all the stages. Also: we need solutions for the scroll distance differing per toolkit. Also: Tap to click on by default."

The stages, in order:

1. A trace format, a recorder, a replay and a probe app, to measure with and to test without hands.
2. An experiment on real GTK, Qt, Chromium and Firefox windows, before anything is built on what it tries.
3. One glide for every app of every toolkit, stopped at a touch, still on the stock library's events.
4. A scroll protocol for our own apps.
5. Our library reads one touchpad, with a switch back to the stock library for each device.
6. Gestures.
7. Click strength and feedback, on pads that have them.
8. Parity, measured, and more devices.

What a person feels first comes at stage 3. Our own reading of contacts comes at stage 5, when it can take a device whole.

The design's leans that stand, as the owner left them:

- The ChromeOS gestures library is read for ideas and never linked or copied.
- Apps of other toolkits get the compositor's glide if the experiment of stage 2 holds; a toolkit where it fails keeps its own.
- In our own apps the compositor decides whether a lift glides and when it stops, and the framework draws it.
- Reduced motion leaves the glide on; the glide has its own switch.
- One set of touchpad settings for all touchpads.

The two the owner changed:

- **Scroll distance in other toolkits.** The same movement scrolls a Qt list 1 point, a GTK 4 list 2.5 and a browser up to 12. The design leaned to accepting that for apps we do not ship. The owner asked for solutions instead; they are looked for in stage 2 and put to the owner before stage 3.
- **Tap to click.** The design leaned to off, as on macOS. It is on by default. (It already was on `main` from the interim work, and the owner had tried it on a laptop: "Tap to click works.")

### Stage 2's answer (2026-12-23)

Stage 2 tried both points on real windows (T479), and the owner answered: "Yes, build both". The build is stage 3 (task T755).

- **The glide.** Apps of other toolkits get the compositor's glide. When a finger catches it, the compositor sends the stop at once, then the event that says fingers rest on the touchpad. GTK 4, Firefox, Chromium and Electron then add no glide of their own. GTK 3 ignores that event, so for its apps alone the stop is sent 300 ms after the last movement; the page stands still at the touch, and the one visible trace is a scroll bar that fades later. Qt never glides by itself.
- **The distance.** A preset for each toolkit, in the compositor, for the touchpad only. The owner had proposed "presets by framework", and asked whether a variable could set the multiplier instead. Only two toolkits take one, each at a cost: Firefox's slows its mouse wheel to about an eighth, and Chromium's replaces options its own start script sets.
- **What stays inexact.** Qt Widgets and GTK 3 have no single factor, so a preset brings them close and no more.

## Why

The owner's reason for a library of our own, given when the design was asked for (2026-12-21): "we'll probably go for our own lib for max control. But we can take some inspiration from Google's and from the macOS timings in a cleanroom fashion."

The owner gave no further reasons with the answer. The design's recommendation rested on its finding that the contacts are what every quality a person notices is judged from, and that the stock library does not give them.

## What it costs, and what is accepted

- The largest of the three to build, and a standing cost: each touchpad we read ourselves is ours to tune and to test. The stock library keeps every other device until then.
- Our palm rejection and taps start behind the stock library's. The design answers that with recorded traces replayed as regression tests and with the switch back for each device.
- Sending a glide to other toolkits holds the protocol's stop back until the glide ends, which departs from the protocol's wording. Stage 2 tries it on real toolkits before anything depends on it.
- Clean room, the owner's condition: values and behavior from public documentation and from what can be observed from outside through public interfaces. No code or tables of constants are copied from another system or library.

## Open

- Whether curves measured on macOS through its public interfaces may be recorded as numbers in this public repository. The owner was asked with the design and has not said; until then such numbers stay out of tracked files.
- Whether the presets hold in apps installed from a store, and on a real touchpad. Stage 2 tried neither.

## Links

- `desktop/compositor/docs/proposals/touchpad.md` (the design).
- Tasks T271 (the design), T478 (stage 1), T479 (stage 2), T755 (stage 3).
- [D200](D200-trackpad-and-scrolling-owned-by-the-compositor.md).
