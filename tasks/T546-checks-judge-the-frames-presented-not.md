---
id: T546
title: Checks: judge the frames presented, not snapshots asked of the app
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T16:54Z
---

## Goal

The checks that say "no wrong picture was shown" (the settled part, the first-frame checks) judge pictures they ask the app to draw, a few tens of milliseconds apart. They do not see what the display was given.

So a flash of one frame can fall between two samples, and a sample can show a state that was never presented. An outside reading of the held-input check's design (T444, 2026-12-22) named this as the limit of every design on today's inspect socket.

Wanted: our compositor, in its headless mode, records every frame it presents for a window, with its time and the input event it follows; a check compares the recording afterwards, and a run whose recording has a gap is unjudged, not passed.

This makes an existing brick better; it waits behind what unblocks others, unless a wrong frame gets past the present checks.

## Done when

- [ ] A design note: what is recorded, at what cost in time and disk for one check, and which checks move to it first
- [ ] The settled part judged on presented frames, with a seeded flash of one frame that it catches
