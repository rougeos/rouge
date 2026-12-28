---
id: T2478
title: Sound: a screen that shares a sound card with the speakers can be chosen
status: queued
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T21:07Z
parent: T498
---

## Goal

On many laptops the speakers and the screen are two settings of one sound card, of which the sound server offers one at a time. While the speakers are in use, a connected screen is not in the list of outputs at all.

A person who connects a television or a screen by HDMI cannot choose it in the sound menu or in Settings, and has no way to know why.

Found while the choice of the output was looked at (T2477). Read in the sound server's sources and documentation, not yet seen on a laptop.

## Done when

- [ ] On a laptop whose speakers and screen share one sound card, a connected screen is in the list of outputs beside the speakers
- [ ] Choosing the screen moves the sound there, choosing the speakers moves it back, and the choice is kept
- [ ] Connecting a screen does not take the sound away from the speakers by itself
- [ ] Seen on a real laptop, or on a made-up card in a test that can fail
