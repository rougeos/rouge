---
id: T582
title: Compositor: the cost of one client binding a global many times grows faster than the count
status: done
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T23:48Z
---

## Goal

Found while checking the blur (T530): one client that binds a global many times costs more than in proportion.

Measured on the build machine, cpu painter, least of three, a fresh client each: binding 5,000, 20,000 and 40,000 times took 4.4, 59.9 and 236.1 ms for wl_compositor, which answers nothing, and 6.6, 64.3 and 245.0 ms for the blur's own global. Four times the binds cost 10 to 14 times; eight times cost 37 to 54 times.

So it is no protocol of ours: it is work per new object that grows with the objects a client already holds, in the compositor, in the Wayland library on the compositor's side, or in the test client's library.

What is not known is which side pays. If it is the compositor's loop, one client can hold every window's frame for a quarter of a second by binding, and that needs a limit; if it is the client's own library, it costs only the client that does it and nothing is owed but a note.

## Done when

- [ ] The side that pays is named with a measurement: the compositor's own loop time during the binds, against the client's
- [ ] If the compositor pays: a bound on it (objects a client may hold, or work done for one client a turn of the loop), with a check; both outside readers, since any client can reach it
- [ ] If the client pays: the finding written where the compositor's limits are listed, and the blur's check argued as what the protocol adds over a plain bind

## Log

- 2026-12-22T23:05Z Read-only look at the Wayland library on the build machine (wayland-backend 0.3.17, its pure-Rust object map; job 20261222-225900-b171):
  - A new object made on the client's side takes the first free slot of the client's map, found by a scan from its start: work that grows with the objects the client holds, so binding n objects costs about n squared on the client.
  - The server side places a client's new id at its given number, no scan.
  - So the curve in the table is most likely the client's own, not the compositor's. Not yet measured: the compositor's CPU time during the binds against the client's; that goes in T530's next remote job (read from /proc, no code change), and its figures come here.
- 2026-12-22T23:35Z Which side pays (T530's job 20261222-230859-522c, pixman, a fresh client each, the CPU time of each process from /proc around the binds, 10 ms ticks):
  - wl_compositor, 40,000 binds with a roundtrip every 256: wall 246-250 ms; the compositor's CPU 0-10 ms; the client's 230-240 ms.
  - rouge_material, the same: wall 249-254 ms; the compositor 10 ms; the client 230-240 ms.
  - At 20,000: the compositor 0-10 ms, the client 50-60 ms. At 5,000: both under one tick.
  - So the client pays nearly all of it, as the library's client-side id search predicts; the compositor's own work stays flat.
- 2026-12-22T23:48Z done

## Result

Closed with a measurement: the compositor does not pay.
At 40,000 binds of one global by one client the wall time is about 250 ms, of which the compositor's own processor time is 0 to 10 ms and the client's 230 to 240 ms; binding the core compositor global and our material global give the same figures.
The growth is in the test client's own library: a new object takes the first free place in its object map, found by a scan from the start, so many live objects cost more than in proportion, to that client alone.
So no limit is added to the compositor. The blur's check now judges what our global adds over the core one for the same number of binds (0 to 1.7 ms at 5,000 and 1.1 to 6.6 ms at 20,000), which is what it was written to guard.
Measured by the blur's agent on the build machine (jobs of 2026-12-22); the figures are in the log above.
