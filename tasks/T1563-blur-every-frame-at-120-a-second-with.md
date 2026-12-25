---
id: T1563
title: Blur: every frame at 120 a second with something moving behind, without a kept picture
status: in-progress
owner: t1563-live-blur
area: kit
created: 2026-12-25
updated: 2026-12-25T22:36Z
parent: T530
---

## Goal

The owner, 2026-12-25, to the Mac coordinator, who passed it on: "I'm now thinking that cached blur won't work when there's video or animation on the background layer. iOS is able to do realtime blurred surfaces at 120hz on iPhone, there's 0 excuses for us not being able to do it as well. Caching can be a cherry on top to lower power consumption, but we should still aim for realtime high performance blur even without it. That's the bar."

Where it stands. A blurred picture is kept until something behind it changes (T530), and one larger picture serves a whole drag (T1512). With a video or an animation behind, neither helps: the blur is made again in every frame, for the whole window.

What is not known is what such a frame costs the card. The figure we have runs from the start of a frame to the card's word that it is done. Our own work on the processor is in it, and so is any wait behind what the apps draw. The card's clock at that moment is not known either. So the first step is to measure, before anything is made faster.

The order:

1. Measure: the time of each step on the card, and a trial with something moving behind a large translucent window in every frame.
2. A design from those figures, on a page, with what each change saves. To look at first: drawing what is behind at a smaller size from the start, blurring only the part that changed, and fewer passes.
3. Build it, one change at a time, each with its reading before and after.

The Mac coordinator reads the other half on the laptop: which clock the card runs at while the desktop draws, and what the driver adds.

Beside it: T608 has the worst case and the scratch picture's size; T1123 keeps the blur in a window that moves or fades.

## Done when

- [ ] What a frame costs is read apart: our own work on the processor, the card's work step by step (what is behind, the blur, the rest), and the wait for the card, at a known clock of the card
- [ ] A trial that anybody can run again: something moving behind a large translucent window in every frame, with no blurred picture kept from one frame to the next
- [ ] In that trial, on both real machines, the whole frame fits 120 pictures a second with room left for the apps' own drawing; the room is written down before the work and agreed with the Mac coordinator
- [ ] The look is as approved (D226): the pictures compared with today's blur within a bound the check states, and nothing shimmers in a moving picture behind
- [ ] The kept picture stays, as a saving of power only: with it off, no frame is late
- [ ] A check in the desktop's run holds the number of steps and of pixels a blur costs, so that it cannot grow unseen

## Log

- 2026-12-25T22:34Z started
- 2026-12-25T22:35Z started
- 2026-12-25T22:35Z assigned: t1563-live-blur
- 2026-12-25T22:36Z Read the blur's drawing code and the earlier readings; plan for step 1 (measuring) sent to kit-coordinator, no code yet. Branch kit/t1563-blur-times from main.
