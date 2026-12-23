---
id: T843
title: Checks: on macOS, asking for one more frame sometimes gets none
status: queued
owner: t674-canvas-zoom
area: kit
created: 2026-12-23
updated: 2026-12-23T13:54Z
---

## Goal

The inspect request `present` draws one more frame, even with nothing changed, and answers once it is on screen (kit/docs/backend.md; T173). Checks ask for it before they take a picture.

On the workflow's macOS runner it once answered "no frame was shown within 10 s".

Measured in run 51343786880, in T779's check, which then asked for a frame after every press:

- Two presses that moved a strip got their frame, and so did the two after them, which changed nothing.
- The next one moved the strip and got its frame.
- The one after that changed nothing, and got none in 10 s. The check stopped there.

So it is not that macOS never draws when nothing changed. The cause is not known: seen once, in one run.

T779's check no longer uses the request. Any other macOS check that does, or that takes a picture through it, can meet this.

To be taken after T779.

## Done when

- [ ] It is known why the request got no frame, from a macOS run that shows it
- [ ] On macOS the request answers with a frame each time, many times in a row with nothing changed, or says at once why it cannot; or backend.md says what it promises there
- [ ] A check in the workflow's macOS job holds it
