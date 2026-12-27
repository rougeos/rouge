---
id: T2205
title: Desktop: the screen locks by itself after ten minutes
status: in-progress
owner: t2204-when-it-locks
area: kit
created: 2026-12-27
updated: 2026-12-27T23:17Z
parent: T1276
---

## Goal

The owner answered it on 2026-12-26 (T1276): it locks by itself after 10 minutes without a touch, and dims 15 seconds before. Each person can change the time or turn it off.

The design is section 7 and step 11 of `desktop/compositor/docs/proposals/lock-and-sign-in.md`. It comes after the lock before a sleep.

## Done when

- [ ] Untouched for ten minutes the screen locks and goes dark; it dims 15 seconds before, and any touch in that time brings it back with nothing lost
- [ ] An app that keeps the screen on keeps it from locking, and the sleep that the base decides stays as it is
- [ ] The time is the person's: ten minutes unless they chose another or none, kept in a file they can read, and followed while the desktop runs
- [ ] The first key or movement on a dark screen only lights it: it is no input to anything

## Log

- 2026-12-27T21:30Z assigned: t2204-when-it-locks
- 2026-12-27T22:47Z started
- 2026-12-27T22:48Z Plan sent to kit-coordinator; waiting for the answer before any code. The one thing not provable headless: switching a screen off so that it keeps its place on the card.
- 2026-12-27T22:58Z A trial for a real card is on kit/t2205-screen-off (08aa404d6): the control command screen_off_probe sets every screen's CRTC ACTIVE to 0 for 1 to 30 s, then on by itself. Hosted gh-52184156322: build and clippy 0. Not yet run on a card.
- 2026-12-27T23:13Z A pack for the test PC (the probe's compositor, a script that puts it in the test session and back, and two trials) is sent to kit-coordinator and os-coordinator. Not yet run on a card.
- 2026-12-27T23:17Z The base tried switching the screen off by the CRTC's ACTIVE alone on a real card: it works, both ways about 0.1 s, the picture back whole, a movement in the dark harms nothing. Not shown: two screens, DisplayPort, a long dark time.
