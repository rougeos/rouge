---
id: T449
title: Scrolling: fingers resting on the trackpad stop a glide at once
status: in-progress
owner: scroll agent
area: kit
created: 2026-12-22
updated: 2026-12-22T07:46Z
---

## Goal

The owner, 2026-12-21, using the desktop on the laptop (relayed by the Mac hardware's coordinator, a message between agents):

"The scroll logic is better, but one thing doesn't feel right [on the laptop]: when stopping the scroll by bringing my fingers down on the trackpad after a flick, it should stop instantly. Please study the macOS behavior."

On macOS, two fingers touching the trackpad during a glide end it at once, before any movement (kit/docs/scrolling.md already describes it). On our desktop nothing tells the app that fingers have touched until they move: the compositor drops the touchpad's hold events, and the renderer's Wayland seat does not listen for them.

Wanted: fingers resting on the trackpad stop a glide at once on our desktop, through the standard hold gesture of the pointer-gestures protocol, so that it also works under other compositors that offer it.

## Done when

- [ ] The compositor offers the pointer-gestures protocol's hold to the surface under the pointer and forwards the touchpad's hold begin and end; a check under the headless compositor sees them arrive.
- [ ] The renderer's Wayland seat hears a hold and the framework stops a glide in range at once (a return past an edge is left alone, one finger does nothing, as on macOS); a behaviour check with real protocol input, seen to fail first.
- [ ] Measured: the time from fingers down to the glide's stop on the laptop, with the Mac hardware's coordinator; the number recorded here.
- [ ] Read by both outside readers before it merges (a new thing a client can learn from the compositor).
- [ ] The owner has tried it on the laptop; their words recorded here. Checked by the coordinator and on main.

## Log

- 2026-12-22T07:46Z started
