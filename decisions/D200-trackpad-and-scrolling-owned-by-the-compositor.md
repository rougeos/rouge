---
id: D200
title: Trackpad feel and scrolling are the compositor's, the same for every app
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D222]
refines: []
specs:
  - specs/02-desktop-environment.md
  - specs/kit-plan.md
---

# D200: Trackpad feel and scrolling are the compositor's, the same for every app

On our desktop the trackpad's feel is decided in one place, the compositor: pointer acceleration, how far a scroll moves, the glide after the fingers lift and its instant stop at the next touch, multi-finger gestures, and the rejection of palms and thumbs. No app and no toolkit decides any of it, so that our own apps and every other app scroll the same. The aim is the feel of macOS or better. The work starts after window frames and the desktop's first pieces are on the image.

**Status:** decided on 2026-12-21 by the owner, in answer to task T271. Nothing is built. The direction and its place in the plan are decided; the way to build it is a lean, not a decision (below).

## Context

On Linux today the input library reports a scroll while fingers are on the trackpad and stops when they lift. What happens next is each toolkit's own affair: GTK, Qt, Firefox, and Chromium with the apps built on it each choose their own scroll speed and their own glide, so two windows side by side scroll differently, and none of them like the trackpad's own system.

The owner had already asked, on 2026-12-15, for natural scrolling and pinch to zoom on the trackpad, and for our own scrolling's edge resistance, bounce and momentum to match macOS "as much as possible"; the desktop spec had touchpad quality as a planned workstream that belongs with the compositor's input handling. Our own apps do their scrolling and their glide inside the framework, fitted against traces recorded on a Mac.

On 2026-12-21 the coordinator of Apple Silicon hardware support relayed the owner's direction to the two other coordinators: a trackpad and scrolling experience at the level of macOS or better, with no individual app handling it, and a split in which the compositor owns the touchpad and gesture pipeline. It also reported what that hardware's kernel already delivers to the input layer: the built-in and the wireless trackpads at their full report rate, with physical resolution, each contact's shape and pressure, and the click-strength settings. Because a message between agents is not the owner's word, the desktop's coordinator wrote the direction down as a task and asked the owner to confirm it and to say when it should start.

## Options considered

For when it starts, as put to the owner:

- **Now**, as a design beside the current work.
- **After window frames and the desktop's first pieces are on the image** (chosen).
- **Not as described.**

For how it is built, named in the question and not yet designed:

- The stock input library, with our own glide added in the compositor.
- The gesture library ChromeOS uses.
- Our own pipeline from the trackpad's raw contacts.

## Why this option

The owner's answer: "Yes, but after window frames and the desktop's first pieces are on the image; And we'll probably go for our own lib for max control. But we can take some inspiration from Google's and from the macOS timings in a cleanroom fashion."

So the direction is confirmed as relayed, and it is placed after the bricks that other work builds on. The reason given for leaning to a library of our own is control. No further reason was given for the order; it follows the project's rule that the fundamental bricks come first.

## What is decided, and what is not

Decided:

- The compositor owns trackpad feel and scrolling for every app; apps and toolkits do not decide it.
- The aim is the feel of macOS, or better.
- It starts after window frames and the desktop's first pieces are on the image.
- What is learned from others is learned clean-room: Google's gesture library and the timings of macOS may inspire the design; their code is not copied.

A lean, in the owner's words "probably", and so not decided:

- A library of our own, from the trackpad's raw contacts, in place of an existing one.

Not decided:

- How apps of other toolkits are kept from adding their own glide on top of ours.
- How a claim of parity is measured. The coordinator's intent is a measurement against macOS on the same trackpad before any such claim.
- Which settings a person gets (natural scrolling is already asked for, on by default; click strength; speed).
- Whether our own apps keep their scrolling in the framework on our desktop or take the compositor's. On other systems they keep it in any case.

## Costs and consequences accepted

- Until this is built, a trackpad on our desktop behaves as on any Linux desktop: each toolkit with its own feel, and our own apps with the framework's.
- A pipeline of our own is a large piece of work that the stock library would have spared: palm rejection, tap and click detection, and acceleration for every trackpad we support, not only one family.
- The compositor gains a part that every input event passes through, which will have to be reviewed as such.

## Links

- `specs/02-desktop-environment.md`: the desktop's requirements, where touchpad quality is listed with the compositor's input handling.
- `specs/kit-plan.md`: where this sits in the order of the desktop's work.
- Task T271.
