---
id: T1591
title: Compositor: full speed of the core only while something moves
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T08:10Z
parent: T1566
---

## Goal

The compositor asks for half of a core's speed all the time (T1513). That puts its drawing on a fast core and leaves the clock where the kernel thinks it is enough.

Tried on one of the two real machines, by turns, during a window's drag: with the full speed a usual picture takes the processor about a third less time, for a small amount of power that is spent only while something moves. The slowest hundredth did not change.

So the full speed is asked for while pictures follow each other, and given back at rest.

## Done when

- [ ] While something moves the desktop asks for the core's full speed, and it gives that back shortly after the last picture; at rest nothing is held
- [ ] Asking is refused silently where the kernel does not allow it; the short turns of T274 stay as they are, read back in a check
- [ ] Each rule has a check seen to fail: asked while moving, given back at rest, no asking and giving back between the pictures of one movement
- [ ] Read on both real machines: time of a pass and the power it takes
