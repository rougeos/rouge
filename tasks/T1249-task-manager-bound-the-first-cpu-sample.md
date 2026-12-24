---
id: T1249
title: Task Manager — Bound the first CPU sample without changing the reader
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:30Z
parent: T961
---

## Goal

T961 cannot align an ordinary update with independent counters using arrival times alone. Find whether the first pair of readings can give a bounded comparison for the image test without a change to Kit.

Use generated counters only. A new controlled app appearing on the second reading may establish an earliest sampling time. Leave the running session untouched.

## Done when

- [ ] Use the unmodified Kit reader and Task Manager controller. Exercise two units of one app, one other app, a missed or late marker, a restart and a delayed delivery. Reject uncertain intervals.
- [ ] Measure the error bounds and show which faulty readings are detectable. State what evidence an installed trial would require. Expose no unit names, paths or private data from a real session.

## Log

- 2026-12-24T05:26Z started
- 2026-12-24T05:27Z T961 timed each unit separately. Checked that Kit lists the folder before it timestamps the first unit and suppresses identical replies. The public source now takes only callbacks. The trial will pass its generated counters directly to the same unmodified worker and use the controller with a generated names source.
- 2026-12-24T05:29Z The first generated Linux run confirmed zero for idle after an unknown first reading. Two busy units totaled 2.012 cores, within the 100 ms reference range of 1.589 to 2.472 and the closer endpoint range of 1.771 to 2.279. The extra two cores and halved readings fell outside both, an extra 0.01 core did not.
- 2026-12-24T05:30Z Reproduced two worker outputs with a silent poll between them. A first counter failed briefly. The next poll learned a baseline, with no change in the published row. A new app on a later poll still gave unknown then known CPU across just two outputs.
  - Creating another controlled app immediately after the first output exposed the missing reading on the next poll. Retesting with a burst before the silent baseline.
