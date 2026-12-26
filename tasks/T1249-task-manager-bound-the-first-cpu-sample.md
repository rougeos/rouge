---
id: T1249
title: Task Manager — Bound the first CPU sample without changing the reader
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:32Z
parent: T961
---

## Goal

T961 cannot align an ordinary update with independent counters using arrival times alone. Find whether the first pair of readings can give a bounded comparison for the image test without a change to Kit.

Use generated counters only. A new controlled app appearing on the second reading may establish an earliest sampling time. Leave the running session untouched.

## Done when

- [x] Use the unmodified Kit reader and Task Manager controller. Exercise two units of one app, one other app, a missed or late marker, a restart and a delayed delivery. Reject uncertain intervals.
- [x] Measure the error bounds and show which faulty readings are detectable. State what evidence an installed trial would require. Expose no unit names, paths or private data from a real session.

## Log

- 2026-12-24T05:26Z started
- 2026-12-24T05:27Z T961 timed each unit separately. Checked that Kit lists the folder before it timestamps the first unit and suppresses identical replies. The public source now takes only callbacks. The trial will pass its generated counters directly to the same unmodified worker and use the controller with a generated names source.
- 2026-12-24T05:29Z The first generated Linux run confirmed zero for idle after an unknown first reading. Two busy units totaled 2.012 cores, within the 100 ms reference range of 1.589 to 2.472 and the closer endpoint range of 1.771 to 2.279. The extra two cores and halved readings fell outside both, an extra 0.01 core did not.
- 2026-12-24T05:30Z Reproduced two worker outputs with a silent poll between them. A first counter failed briefly. The next poll learned a baseline, with no change in the published row. A new app on a later poll still gave unknown then known CPU across just two outputs.
  - Creating another controlled app immediately after the first output exposed the missing reading on the next poll. Retesting with a burst before the silent baseline.
- 2026-12-24T05:30Z checked: Use the unmodified Kit reader and Task Manager controller. Exercise two units of one app, one other app, a missed or late marker, a restart and a delayed delivery. Reject uncertain intervals.
- 2026-12-24T05:30Z Linux arm64 passed 109 checks in ten generated cases. A delayed reply widened the last window to 426 ms. Using receipt times alone understated CPU by 0.423 core. Rejected absent, late or replaced markers and a restart.
  - The silent poll with a burst returned 0.198 core. Pairing nonconsecutive observations would wrongly require 1.085 to 1.194 cores. Both reference methods would flag the correct result. First two publications alone cannot establish consecutive observations.
- 2026-12-24T05:31Z Replay and installation prerequisites are in build/t1249/README.md. Both T961 comparison scripts match their originals. Checked the source and result digests.
  - A first pair can support bounds if the harness proves a fresh uninterrupted stream, both unit lifetimes, the marker creation window and consecutive polls. The trial assumes each one-second timer takes at least 0.9 s and rejects second receipts at or beyond 1.8 s. The timer guarantee was not established on an image. Otherwise report inconclusive.
- 2026-12-24T05:31Z checked: Measure the error bounds and show which faulty readings are detectable. State what evidence an installed trial would require. Expose no unit names, paths or private data from a real session.
- 2026-12-24T05:31Z blocked: Awaiting Apps coordinator review of the generated comparison and its timing assumptions. Installed testing remains with OS.
- 2026-12-24T05:32Z The coordinator repeated 109 checks in ten cases against the unmodified reader in 19.8 s. Stable busy use was 1.997 cores within 1.758 to 2.270 with direct samples. The false alarm during the burst and the delayed receipt were reproducible.
  - The minimum timer interval on the installed system remains unconfirmed. OS has the comparison requirements for T853.
- 2026-12-24T05:32Z done

## Result

A fresh worker and a new controlled app narrow the first interval only if the two observations are consecutive. A silent poll can make both a match and a disagreement unreliable.

The coordinator replayed ten generated cases on Linux arm64. Large errors were detectable in the busy sample, but a difference of 0.01 core was within the bounds. The installed comparison still needs independent timing in T961 and T853.
