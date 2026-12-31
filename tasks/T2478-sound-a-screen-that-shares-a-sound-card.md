---
id: T2478
title: Sound: a screen that shares a sound card with the speakers can be chosen
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T13:40Z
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

## Log

- 2026-12-29T12:33Z started
- 2026-12-29T12:33Z Built on branch base/hdmi-choice: the speakers and the screens of one card are outputs at the same time, so the screen is chosen like any output. Connecting a screen does not move the sound. Tried with made-up device names on the build machine; not yet in an image or on a laptop.
- 2026-12-29T12:33Z Left: the list in Settings and the sound menu should leave out a screen output with nothing connected (desktop work, to land with this).
- 2026-12-29T12:34Z The repair is written and read. On a computer whose speakers and screen sockets are one sound card, a connected screen is now in the list of outputs, and the speakers stay in use until somebody chooses the screen. Tried with the real sound services and a made-up card.
  - It lands together with a small change of the desktop's, which leaves out sockets with nothing connected. Not tried yet: an image, and a real laptop.
- 2026-12-29T13:40Z Goes with the twenty-ninth joint branch, together with the desktop's side (T2614).
