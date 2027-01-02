---
id: T3198
title: Touchpad 5d: our reader drives a laptop's touchpad, compared with the stock one and tried by the owner
status: in-progress
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T11:10Z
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
- 2027-01-02T10:08Z Join written on kit/t3198-pad-join (e433a4d05a): one library per pad, its events go into the same functions as the stock library's; hosted build and unit tests started.
- 2027-01-02T10:29Z Hosted build and tests pass (867 unit tests, clippy, both workspaces). Starting the desktop run with the new device checks.
- 2027-01-02T10:43Z First desktop run: swipes, taps, presses, two pads, unplug, session switch pass; time 99th percentile 367 us ours, 308 us stock. Failures were the checks' own (pinch not asked for, flick on the button area, reader check expecting a silent pad). Fixed, run started again.
- 2027-01-02T11:10Z Device checks green on arm64 (run 53287501856): join 65 PASS, desktop swipe 8+8, reader 52, input 28; kernel event to app p99 349 us ours, 322 us stock, max 485. Waiting for the rest of the run, then the planted faults.
