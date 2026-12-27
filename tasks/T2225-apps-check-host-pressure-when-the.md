---
id: T2225
title: Apps — Check host pressure when the workspace replay deferred
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2026-12-27T22:02Z
parent: T118
---

## Goal

A memory warning stopped the first T2216 replay. Check whether the filesystem activity is transient, whether any redundant waits remain and whether any area is running a large file operation.

Leave system services and active work alone. Report private machine details only to the owner.

## Done when

- [ ] Check with coordinators and compare repeated readings of memory pressure, swap traffic and active work.
- [ ] Retire only confirmed obsolete Apps waits, confirm the current watches and identify any unresolved cause.

## Log

- 2026-12-27T22:02Z started
- 2026-12-27T22:02Z The workspace replay finished when pressure returned to normal. The system event service remained busy across several readings, with no further swap writes over the first 27 seconds.
  - Asked the five other areas about file operations. The Mac coordinator reports no activity. The Apps coordinator and backup are both listening.
