---
id: T1118
title: Kit — Shared animated zoom and two-finger pan for Preview
status: in-progress
owner: t369-scroll
area: kit
created: 2026-12-23
updated: 2026-12-23T23:56Z
parent: T643
---

## Goal

Owner, 2026-12-23, in T643

Just one thing: let’s animate the zoom in/out. And make sure we properly support 2 finger zoom and 2 finger pans in the zoomed image. These should be kit primitives.

Preview has a centered picture inside a scroll view with free panning at explicit scales. Fit draws a different element. A pinch over either currently does nothing, and a zoom button changes size in one step. The canvas has its own zoom behavior.

Give apps a shared Kit primitive using T1025 and T134. Keep zoom about the gesture point, pan freely when enlarged and let a command animate to a scale. The viewer needs to know when a gesture settles to sharpen the image without decoding at every frame.

## Done when

- [ ] Agree the public Kit interface and share a local sample with Apps for T643. Reuse existing input, motion and reduced motion support. Keep app commands, scale limits and document decoding with the app.
- [ ] Show animated in and out and direct two-finger zoom and pan, including a diagonal gesture and all four edges. Let a new gesture interrupt motion. Keep the point under the pinch stable wherever the bounds allow it.
- [ ] After design approval check the shared behavior on both Linux targets. Record actual touchpad coverage separately from synthetic events, publish the change for apps and land it.

## Log

- 2026-12-23T23:55Z assigned: t369-scroll
- 2026-12-23T23:55Z started
- 2026-12-23T23:56Z started: Reading what the canvas does for its own zoom and pan, T674's lessons, and what the renderer can do without a commit a frame. A short interface note for the coordinator and Apps comes first.
