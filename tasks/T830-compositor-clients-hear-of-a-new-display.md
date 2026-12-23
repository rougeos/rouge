---
id: T830
title: Compositor: clients hear of a new display scale before the first picture at it is drawn
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T15:28Z
---

## Goal

When a display's scale or its way of drawing changes, each client is told the scale it is to draw at. Today that news goes out at the end of the main loop's turn, and the same turn draws the first picture at the new scale.

So a client hears of it only after that picture. It starts its own new picture one drawing later than it could.

Measured with the CPU painter on a loaded Linux machine (2026-12-23, T511), switching to the shrink way at 1.5 on a 1200x900 output:

- the turn took 45 to 130 ms, the median of each round; the slowest took 724 ms
- the client had the news within 50 ms in 25 of 120 switches

To do: send the clients what is waiting for them once every surface has been told, before the first drawing. The change is in `desktop/compositor/src/scale.rs`.

Nothing is lost today: windows are drawn stretched for a moment and then sharp. This makes that moment shorter, so it can wait.

The check that met this (`scale_ways`, which read the scale once after 50 ms) is corrected with T511's step 2, not here.

## Done when

- [ ] A client's preferred scale is on its way before the first frame at the new scale is drawn: a check reads the time of both and fails without the change
- [ ] The switch's own checks (`scales`, `scale_ways`, `scale_follow`) pass on both renderers

## Log

- 2026-12-23T15:28Z started
- 2026-12-23T15:28Z Written on kit/t830-scale-told, on top of T511's step 2 (it uses that branch's way to wait for a client's scale). Its first compile is the desktop run started now.
  - What the clients were told is sent once every surface has been told, before the first picture: at a change of the scale, at a change of the way alone, and where the way changes by itself.
  - The check in `scale_ways` holds the loop for 1.5 s where it goes on to that first picture. The client must have the new scale before the command is answered. Not yet seen to fail without the change.
