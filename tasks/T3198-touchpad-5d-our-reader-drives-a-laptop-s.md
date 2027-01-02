---
id: T3198
title: Touchpad 5d: our reader drives a laptop's touchpad, compared with the stock one and tried by the owner
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T09:59Z
parent: T3194
---

## Goal

The pieces are joined: the compositor's reader feeds the library, and its events go where the stock library's went.

It is compared with the stock library on the same strokes, and then tried by the owner on a laptop. It stays off for everybody until the owner says it feels right.

Design: desktop/compositor/docs/proposals/touchpad.md, section 10.2.

## Done when

- [ ] Each trace, played to the stock library and to ours, gives the same clicks, taps and buttons, and each difference that is meant is written down
- [ ] Desktop switching, zoom, the swipe from the edge, settings and the glide work as before with our reader, on both processors
- [ ] From the kernel's event to the app in under 2 ms for 99 of 100, measured
- [ ] The owner has tried it on a laptop: diagonal panning in Bleed, palms, taps and the glide's stop

## Log

- 2027-01-02T07:23Z Coordinator: recording what the fingers did during a session, started by the person and off otherwise, belongs to this piece too (T3194's second point).
- 2027-01-02T07:27Z Coordinator: the owner's trial is on a laptop's touchpad and on an external one (D284).
- 2027-01-02T09:59Z started
- 2027-01-02T09:59Z Started. The reader (T3195) and the library (T3196, T3197) are merged on kit/t3198-pad-join. It stays off for everybody until the owner has tried it.
