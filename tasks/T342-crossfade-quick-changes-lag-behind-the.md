---
id: T342
title: CrossFade: quick changes lag behind (the default waits for the fade in progress)
status: queued
owner: unassigned agent
area: kit
created: 2026-12-21
updated: 2026-12-21T11:49Z
---

## Goal

The owner, 2026-12-21T11:44Z, in the now-playing round (T313), on a title that changes on Next and Previous through CrossFade: 'more glitchy than it was before ... Is it the standard control swap? It was way better before.'

The agent's reading of the code, not verified live: CrossFade's default, whileChanging="wait", holds a second change until the first fade has ended, so under quick presses the text lags behind what changed with it. The hand-written fade it replaced let the new content enter at once while the old one left from where it was (what the control calls "interrupt").

The round's preview now lets the owner compare the three. This task takes the answer to the control: its default under quick changes, and whether "wait" should exist at all.

## Done when

- [ ] The owner's comparison in T313's preview is recorded here (own fade, CrossFade wait, CrossFade interrupt)
- [ ] CrossFade's default under quick changes is what the owner chose, with a behaviour check that sends three changes inside one fade and reads that the last content is the one entering at once
- [ ] D214's record says what changed from its first version and why
