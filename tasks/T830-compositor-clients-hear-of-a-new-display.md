---
id: T830
title: Compositor: clients hear of a new display scale before the first picture at it is drawn
status: done
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T16:54Z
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

- [x] A client's preferred scale is on its way before the first frame at the new scale is drawn: a check reads the time of both and fails without the change
- [x] The switch's own checks (`scales`, `scale_ways`, `scale_follow`) pass on both renderers

## Log

- 2026-12-23T15:28Z started
- 2026-12-23T15:28Z Written on kit/t830-scale-told, on top of T511's step 2 (it uses that branch's way to wait for a client's scale). Its first compile is the desktop run started now.
  - What the clients were told is sent once every surface has been told, before the first picture: at a change of the scale, at a change of the way alone, and where the way changes by itself.
  - The check in `scale_ways` holds the loop for 1.5 s where it goes on to that first picture. The client must have the new scale before the command is answered. Not yet seen to fail without the change.
- 2026-12-23T15:40Z The desktop run 51368943376 on 313b32828 is green on both renderers, with no FAIL and no UNJUDGED. `scales`, `scale_ways` and `scale_follow` pass.
  - With the loop held for 1.5 s where it goes on to the first picture, a client has the new scale at its first look, 50 ms after the switch: for a change of the way and of the scale.
  - Not done yet: the same check seen to fail without the change. That is one short job on the build machine, after T511's.
  - On this branch too, as a commit of its own: `launches.from-bus.across-the-quiet-end` waits for the deliveries, 10 s at most, before it counts them. It read them after a fixed half second. It needs a kit run.
- 2026-12-23T16:03Z The check fails without the change (hosted job gh-51375107068, on 1d0dd2e39): the client is told after 1,555 and 1,506 ms, only once the held loop goes on. With the change it is told at its first look, after 50 ms.
  - An earlier try said the fault went unnoticed. That job's script ran the wrong step, so it proved nothing.
- 2026-12-23T16:03Z checked: A client's preferred scale is on its way before the first frame at the new scale is drawn: a check reads the time of both and fails without the change
- 2026-12-23T16:03Z checked: The switch's own checks (`scales`, `scale_ways`, `scale_follow`) pass on both renderers
- 2026-12-23T16:54Z done

## Result

On main with 829a6291c. Read by the coordinator: kit run 51380399829 (arm64 and macOS), desktop run 51382890128; the landed tree is the tested one.
