---
id: T342
title: CrossFade: quick changes lag behind (the default waits for the fade in progress)
status: in-progress
owner: cross-fade agent
area: kit
created: 2026-12-21
updated: 2026-12-21T11:59Z
---

## Goal

The owner, 2026-12-21T11:44Z, in the now-playing round (T313), on a title that changes on Next and Previous through CrossFade: 'more glitchy than it was before ... Is it the standard control swap? It was way better before.'

The agent's reading of the code, not verified live: CrossFade's default, whileChanging="wait", holds a second change until the first fade has ended, so under quick presses the text lags behind what changed with it. The hand-written fade it replaced let the new content enter at once while the old one left from where it was (what the control calls "interrupt").

The round's preview now lets the owner compare the three. This task takes the answer to the control: its default under quick changes, and whether "wait" should exist at all.

## Done when

- [ ] The owner's comparison in T313's preview is recorded here (own fade, CrossFade wait, CrossFade interrupt)
- [ ] CrossFade's default under quick changes is what the owner chose, with a behaviour check that sends three changes inside one fade and reads that the last content is the one entering at once
- [ ] D214's record says what changed from its first version and why

## Log

- 2026-12-21T11:57Z started
- 2026-12-21T11:57Z assigned: cross-fade agent
- 2026-12-21T11:57Z Owner, 2026-12-21T11:53Z, in T313's thread, under 'Still off': 'We need to be able to use the standard crossfade control.' (verified in the task file).
  - Started: the control's own agent measures three changes inside one fade under both settings with the frame recorder, writes the check for quick changes first, and prepares the control's change so that it is right without a prop. Not landed before the owner has judged 'CrossFade, at once' in T313's preview.
- 2026-12-21T11:59Z Started on branch kit/t342-cross-fade-quick from main (9eecab9f).
  - Measurement written into the behaviour check (cross_fade.py, quick): three changes 60 ms apart inside one 250 ms fade, every frame printed for the default (wait), interrupt and wait boxes; checks .latest-at-once (the last content drawn within 180 ms of the first change's), .continues (a leaving layer goes on from its opacity, never brightens or comes back to full), .width (ends at the last content's width), judged on the default.
  - The remote machine was busy (one run, one queued): measuring through a workflow run on the branch instead.
