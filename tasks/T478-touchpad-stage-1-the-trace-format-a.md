---
id: T478
title: Touchpad, stage 1: the trace format, a recorder, a replay and a probe app
status: in-progress
owner: t271-touchpad
area: kit
created: 2026-12-22
updated: 2026-12-22T13:17Z
---

## Goal

Stage 1 of the touchpad pipeline (the design is desktop/compositor/docs/proposals/touchpad.md, sections 9 and 10; D222).

The owner, 2026-12-22, on the design: "Go with all the stages."

Nothing changes for a person in this stage. It builds what every later stage is measured with: a format for a recorded touchpad trace, a recorder as a development tool, a replay that feeds a trace back without hands, and a small probe app that shows what an app receives, on our desktop and on macOS.

Clean room, the owner's word on T271 (2026-12-21): "we'll probably go for our own lib for max control. But we can take some inspiration from Google's and from the macOS timings in a cleanroom fashion." Values and behavior come from public documentation and from what can be observed from outside through public interfaces; no code or tables copied from another system or library.

## Done when

- [ ] desktop/touchpad/ exists as its own Cargo workspace (no build shared with the compositor or the renderer), MIT, with the trace format written down and versioned, and unit tests.
- [ ] The recorder reads a touchpad's contacts on a development machine and writes a trace; the replay feeds a trace to the headless compositor at its recorded timing, and a check replays one trace twice and gets the same events both times.
- [ ] The probe app shows and logs what an app receives for a scroll, a glide, a pointer move, a tap and a pinch: on our desktop as a kit app, and on macOS through public interfaces only; what it logs is one format on both.
- [ ] A device's name, ids and per-device figures stay out of tracked files; a trace recorded on real hardware is kept untracked until the coordinator has said where such traces may live. Numbers measured on macOS stay out of tracked files until the owner has answered that question.
- [ ] The desktop workflow runs the new workspace's checks, with their measured time in the check's table; read by the coordinator and on main.

## Log

- 2026-12-22T13:12Z started
- 2026-12-22T13:16Z Started. Plan sent to the coordinator before any code:
  - workspace desktop/touchpad/ with trace, record and replay crates
  - trace format v1 (JSON lines, one whole state per kernel frame, the stock library's own events beside the contacts)
  - the replay through the headless compositor's test requests
  - a probe log format shared by a kit app on our desktop and a Swift AppKit probe on macOS
  - Waiting for the coordinator's answer.
- 2026-12-22T13:17Z The coordinator approved the plan with answers and conditions:
  - the test requests' small changes (time_us, relative motion) behind the same gate
  - both Linux writers, each log naming its writer and level
  - the Swift probe at desktop/touchpad/probe/macos/
  - the workspace's checks in a job of their own
  - order: format, generator, reader; then replay and the twice-equal check; then the recorder; then the probes
