---
id: T2634
title: Dev environments: programs in a container get a moment to end when it is stopped
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T19:05Z
---

## Goal

When an environment is stopped, or ends because nobody uses it, the programs in its containers are ended at once. A database there gets no time to finish what it writes.

They should first be asked to end and have a few seconds for it.

## Log

- 2026-12-29T15:45Z started
- 2026-12-29T15:57Z Built: a stop, a sign-out or a shutdown asks what runs in the containers to end and waits up to 10 s (a sign-out gives its own 5 s). EE1 to EE28 pass on arm64; EE26 to EE28 fail without the change.
- 2026-12-29T16:02Z Network holder: of four points from a reading, two were repaired (tests red first) and two do not hold as described; person-net tests pass. Not yet on an image or x86_64.
- 2026-12-29T16:04Z Built: programs in an environment are asked to end and have 10 seconds at a stop, a restart or a shutdown, and 5 at a sign-out; then they are ended. 28 of 28 checks pass on ARM. In image 29.
  - Two small faults of the network service that all apps share were repaired on the way.
- 2026-12-29T17:25Z In image 29. Its first build is ending; the full run comes right after.
- 2026-12-29T19:05Z In image 29, whose full run began at 18:34Z; it goes on with that run's result.
