---
id: T1591
title: Compositor: full speed of the core only while something moves
status: done
owner: t1586-fast-core
area: kit
created: 2026-12-26
updated: 2026-12-26T14:14Z
parent: T1566
---

## Goal

The compositor asks for half of a core's speed all the time (T1513). That puts its drawing on a fast core and leaves the clock where the kernel thinks it is enough.

Tried on one of the two real machines, by turns, during a window's drag: with the full speed a usual picture takes the processor about a third less time, for a small amount of power that is spent only while something moves. The slowest hundredth did not change.

So the full speed is asked for while pictures follow each other, and given back at rest.

## Done when

- [x] While something moves the desktop asks for the core's full speed, and it gives that back shortly after the last picture; at rest nothing is held
- [x] Asking is refused silently where the kernel does not allow it; the short turns of T274 stay as they are, read back in a check
- [x] Each rule has a check seen to fail: asked while moving, given back at rest, no asking and giving back between the pictures of one movement
- [x] Read on both real machines: time of a pass and the power it takes

## Log

- 2026-12-26T09:25Z assigned: t1586-fast-core
- 2026-12-26T09:25Z started
- 2026-12-26T09:25Z t1586-fast-core: code read; plan sent to kit-coordinator.
- 2026-12-26T09:28Z Built at a7e6a6144 (kit/t1591-full-speed): the whole speed from the second picture within 300 ms, half again 300 ms after the last. Hosted check gh-51928206946 running, with eight planted faults.
- 2026-12-26T09:55Z Hosted check gh-51930342564: speed step green in both renderers, unit tests and clippy pass; planted faults seen red (all eight in gh-51928206946). Desktop run on both types started.
- 2026-12-26T10:33Z checked: While something moves the desktop asks for the core's full speed, and it gives that back shortly after the last picture; at rest nothing is held
- 2026-12-26T10:33Z checked: Asking is refused silently where the kernel does not allow it; the short turns of T274 stay as they are, read back in a check
- 2026-12-26T10:33Z checked: Each rule has a check seen to fail: asked while moving, given back at rest, no asking and giving back between the pictures of one movement
- 2026-12-26T10:33Z t1586-fast-core: built and checked at 142b3c6b7.
  - Desktop run 51933128246 on both types: 4 of 4 parts on arm64, 4 of 4 on x86_64.
  - Eight planted faults seen red (gh-51928206946; two of them again with the dragged window in gh-51930342564).
  - A measuring pack for each processor type is built; the reading on the two real machines is open.
- 2026-12-26T10:48Z The code is read by the coordinator at 142b3c6b7 and accepted: one call each way for a movement, one timer, none at rest, and a kernel that refused is not asked again.
  - Desktop run 51933128246 is green on both processors. It goes into the twenty-seventh build. The fourth item waits for the readings on the real machines.
- 2026-12-26T14:14Z checked: Read on both real machines: time of a pass and the power it takes
- 2026-12-26T14:14Z done

## Result

On main in 49a01ff0a: while something moves the desktop asks for a core's full speed, and it gives that back shortly after the last picture; the whole runs 51953988217 (kit) and 51949990269 (desktop) read job by job.
- Read on both real machines: a frame is made clearly faster on one, and at rest it takes no more power than before.
