---
id: T510
title: Touchpad: the framework-level probe app and its log (split from stage 1)
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T13:42Z
---

## Goal

Touchpad stage 1 (T478) asks for a probe that shows and logs what an app receives for a scroll, a glide, a pointer move, a tap and a pinch, on our desktop as an app of the framework.

That half needs a log writer in the framework's renderer backend beside the scroll recorder (pointer moves, buttons and pinches, in the same format as the macOS probe's log), which means a renderer build and the renderer's current event types. It is split out of T478 so that the trace format, the replay, the recorder and the macOS probe can land first.

Starts after T478's first parts and the held input (T444) are on main, since both touch the same backend files.

## Done when

- [ ] A probe app of the framework shows and logs what it receives for a scroll, a glide, a pointer move, a button and a pinch, in the same format as the macOS probe's log (the log's first line names its writer and level, "framework")
- [ ] The log writer is off unless asked for, costs nothing when off, and writes nothing of the machine or the person
- [ ] A check feeds a replayed trace to the headless compositor with the probe running and reads the probe's log; read by the coordinator and on main
