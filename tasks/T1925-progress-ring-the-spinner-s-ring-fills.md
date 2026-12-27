---
id: T1925
title: Progress ring: the spinner's ring fills as work goes on
status: in-progress
owner: t1925-progress-ring
area: kit
created: 2026-12-27
updated: 2026-12-27T14:18Z
parent: T1609
---

## Goal

The standard spinner can also show how far something is.

The owner chose the ring for this reason, 2026-12-27 (T1609): "I like with D that it can also be used as a progress bar that fills over time."

It starts when T1609's spinner is on main.

## Done when

- [ ] The library has a ring that fills from 0 to 1 in the spinner's drawing and sizes, and moves evenly between values
- [ ] It says its value to a screen reader, and the page says when a ring is used and when a bar
- [ ] Going from not knowing how long to knowing it is one movement, without a jump

## Log

- 2026-12-27T13:09Z assigned: t1925-progress-ring
- 2026-12-27T13:09Z Starts now: the owner asked for it on the store's Updates page (T508, 2026-12-27): "Let's have a spinner with progress or something (or new standard spinner supports progress)." The way of drawing is planned first, then a round with the owner.
- 2026-12-27T13:09Z started
- 2026-12-27T13:10Z Read the renderer (pin fe146d9): an icon is a fixed raster, but a canvas stroke can be trimmed by a live value on the drawing thread (El::live_trim), and turned by live_rotation. So no renderer patch is needed; plan sent to kit-coordinator, waiting before code.
- 2026-12-27T13:10Z Plan sent. Waiting for kit-coordinator's answer before code.
- 2026-12-27T13:14Z First build of the design is pushed (kit/t1925-progress-ring): backend arc.rs draws both the turning and the measured arc, Spinner takes a value, the bar's motion rule moved to useShareMotion.ts, canvas entry 'Spinner: progress'. Not compiled yet; a hosted job does that, takes pictures and a film and compares with today's spinner.
- 2026-12-27T13:26Z First hosted run gh-52114068293: compiles, core tests pass, the change from turning to a share has no hop in the off-screen film. Drawing the turning arc ourselves cost up to 2.7 times more CPU per frame than today's loop and was about half a pixel heavier, so by the coordinator's rule the unknown state is today's icons again and the arc takes over from the loop's place. Second build pushed.
- 2026-12-27T13:46Z Pictures and a film are ready for the coordinator (hosted runs gh-52115439057, gh-52116689156, gh-52117271582).
  - Unknown state is today's spinner: same element, same CPU per frame; a known ring at rest draws no frames.
  - Turning to share and back: no hop in the film.
  - Short of done the ring now keeps a gap, so 99% does not read as done.
  - Not yet: behaviour checks with faults, documents, change note, the owner's round; nothing built on the owner's Mac.
- 2026-12-27T13:51Z Coordinator's four changes made (11a21d831): share spread over the ring to the last percent, an updates page entry (Spinner: progress) with the table moved to Spinner: shares, list's ink on selected rows in yellow and blue. Pictures and film in hosted job gh-52118301473.
- 2026-12-27T13:59Z Pictures and a film of the updates entry sent to kit-coordinator (11a21d831; gh-52118301473 types and canvas, gh-52118907102 film). Seen in the film: the button's place is empty ~0.6 s after the press (the spinner's wait and fade); asked how to treat it.
- 2026-12-27T14:09Z isImmediate added and the made-up download reports twice a second (03b334886). Film gh-52119946827: ring behind the words by up to 9.7 points with steps of up to 8; a travelling ring is one step behind when a report lands. Sent to the coordinator with choices for the travel rule.
- 2026-12-27T14:18Z Made-up download now steps 1-4 points (82dbd1af0); stills sent to the coordinator. Words minus ring at most 6.8 (gh-52121072597). Waiting for the coordinator's word for the Mac build.
