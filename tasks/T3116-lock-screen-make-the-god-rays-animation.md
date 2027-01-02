---
id: T3116
title: Lock screen: make the god rays animation less static
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T22:42Z
waiting: the owner
parent: T310
preview: canvas kit/t3116-light-rays: Lock screen: how the light moves (compare)
---

## Goal

Design round: tweak the lock screen gold background animation so the god rays feel more alive rather than static, while keeping the calm, refined feel (and preserving T3056 reduced-motion behavior).

The owner, 2027-01-01: "Let's get an agent to tweak the lock screen animation: I find the god rays too static."

Show a few distinct motion options side by side in Open Preview (e.g. livelier lateral/angular drift, breathing intensity/width, multi-layer overlapping shaft parallax or gentle sway — keeping GPU/power cost comparable to today's shader in kit/crates/backend-rune/src/scene/) so the owner can compare them in motion before landing.

## Thread

- 2027-01-01T21:09Z agent, state: seen, drawing
- 2027-01-01T21:46Z agent, iteration 1: Four ways for the light to move, beside today's. In 1 the whole fan of rays turns; in 2 the rays come and go one by one; in 3 two layers of rays slide over each other; 4 is a little of 1 and 2.
  - Open Preview, then switch at the top left: Today, 1, 2, 3, 4. Give each about 10 seconds. Also there: Blue, Slower and Faster, and "All, small" to see them side by side.
  - Today's barely moves: the rays turn a fifth of a degree in 5 seconds.
  - My pick: 4, Calm mix. The clock is lit by the rays, so in 4 it goes a softer gray for a few seconds now and then.
  - What each costs the battery is measured before one is built in.
  - your turn: which number, and should it be slower or faster?

## Done when

- [ ] Canvas design-round preview shows distinct livelier god-ray animation options beside today's animation for the owner to compare in Open Preview
- [ ] Owner chooses the preferred motion (and tweaks if needed) in the thread
- [ ] Chosen god-ray motion lands in kit/crates/backend-rune/src/scene/ with T3056 reduced-motion intact and checks green on both architectures

## Log

- 2027-01-01T21:09Z started
- 2027-01-01T21:42Z First version on kit/t3116-light-rays (51299dd569): a scene number 'motion' with today's as the default and four to compare (swaying fan, breathing rays, crossing layers, calm mix), in the entry 'Lock screen: how the light moves (compare)'. Filmed off screen: today's fan turns 0.16 degrees in 5 s. GPU times too noisy to compare yet (busy machine): to be measured again. Sent to the coordinator for a look before the owner
- 2027-01-01T21:46Z preview: canvas kit/t3116-light-rays: Lock screen: how the light moves (compare)
- 2027-01-01T21:46Z Posted iteration 1 after the coordinator's look (a4d54a1b24; motions numbered 1 to 4 in the switch). Reduced motion holds the scene: each of the four, held, filmed off screen at 0, 3 and 6 s, gave byte-identical frames. The native module Open Preview needs is built on the owner's Mac from this commit's Rust. Waiting on the thread
- 2027-01-01T21:53Z Blue, motion 4, filmed for 60 s: the clock's digits never go darker than with today's motion (lightest measure 0.53 against 0.54), and stand at 3.3:1 or better against the usual ground behind them. The weakest moment is a bright shaft behind a digit (1.8:1 against that patch, today 2.7:1), still readable in the picture. Light floor left as it is
- 2027-01-01T21:58Z Hosted Linux run (gh-53205237232): the entry builds and draws, and each of the five choices in its switch takes the press. That runner has no graphics card, so it shows the scene's flat ground only: the light itself was seen in off-screen renders on a Mac
- 2027-01-01T22:42Z GPU time measured again off screen, the Mac still very busy (load 27 to 67): best of 3 to 6 runs, whole frame: today 8.1 ms, sway 7.9, breathing 8.0, layers 7.6, mix 7.4; medians 8.0 to 10.2. No cost difference can be told apart from the noise, so within 10 percent is NOT shown. To be measured on the M1 Air once one is chosen
