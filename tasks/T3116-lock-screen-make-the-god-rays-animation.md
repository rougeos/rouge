---
id: T3116
title: Lock screen: make the god rays animation less static
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-01
updated: 2027-01-01T21:09Z
parent: T310
---

## Goal

Design round: tweak the lock screen gold background animation so the god rays feel more alive rather than static, while keeping the calm, refined feel (and preserving T3056 reduced-motion behavior).

The owner, 2027-01-01: "Let's get an agent to tweak the lock screen animation: I find the god rays too static."

Show a few distinct motion options side by side in Open Preview (e.g. livelier lateral/angular drift, breathing intensity/width, multi-layer overlapping shaft parallax or gentle sway — keeping GPU/power cost comparable to today's shader in kit/crates/backend-rune/src/scene/) so the owner can compare them in motion before landing.

## Thread

- 2027-01-01T21:09Z agent, state: seen, drawing

## Done when

- [ ] Canvas design-round preview shows distinct livelier god-ray animation options beside today's animation for the owner to compare in Open Preview
- [ ] Owner chooses the preferred motion (and tweaks if needed) in the thread
- [ ] Chosen god-ray motion lands in kit/crates/backend-rune/src/scene/ with T3056 reduced-motion intact and checks green on both architectures

## Log

- 2027-01-01T21:09Z started
