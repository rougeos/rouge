---
id: T369
title: Scrolling on our desktop: the distance for a finger's travel (too sensitive on the first hardware run)
status: in-progress
owner: trackpad agent
area: kit
created: 2026-12-21
updated: 2026-12-21T23:59Z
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
