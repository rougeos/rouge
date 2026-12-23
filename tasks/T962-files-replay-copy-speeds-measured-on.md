---
id: T962
title: Files — Replay copy speeds measured on slow disks
status: in-progress
owner: Files transfer agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:20Z
parent: T911
---

## Goal

Use the observations from Kit T914 in the Files speed meter and shared transfer queue. A 24 MiB copy on the earlier implementation could go five seconds between reports. The proposed change reduces the time between reports on a slow volume.

Check the rates someone would see while copying, including the first update, two simultaneous copies, a stall and finalization. Keep the measurements separate from expectations about real devices.

## Done when

- [ ] Replay the original and revised 5 MB/s and revised 20 MB/s readings from Kit. Report the time until the first rate, the range of observed rates, any false stall and what happens at the last write.
- [ ] Keep a small deterministic regression test for the measured behavior, including a clock tick between updates and concurrent copies. Check the production queue and speed meter. No simulated throughput belongs in production.
- [ ] Review the results with Kit. Verify both Linux targets before landing any test change.

## Log

- 2026-12-23T18:20Z started
- 2026-12-23T18:20Z Read the six T914 series and T911 behavior. Kit’s JS reporter in bec22272c matches the measured Kit revision. Replaying via its controlled native counter, actual 100 ms reporter, Files queue and an independent Files meter. The supplied counts are MiB, while the device limits are decimal MB/s.
