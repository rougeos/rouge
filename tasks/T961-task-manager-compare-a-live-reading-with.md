---
id: T961
title: Task Manager — Compare a live reading with the session counters
status: in-progress
owner: Apps measurement agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:43Z
blocked: Waiting for Kit and OS on the interval check and controlled T853 workloads. The generated check cannot verify a signed-in image.
parent: T506
---

## Goal

Prepare the read-only part of the image check for T853. Use the real Task Manager controller and Kit T788 with a generated session first. Compare what the controller returns with the counters covering the same interval. Include an installed app, a desktop app and the exit of one of them.

Only report counts, differences and timing. Keep app identities and private information out of the report. The OS coordinator controls the image and the signed-in test account.

## Done when

- [x] Show a known idle interval, two busy units of one app, a restart and a missing reading through the real controller. Determine whether a difference comes from the sampling interval or an incorrect calculation.
- [ ] Give OS a bounded read-only check that works without a window or a new service. Exercise it with generated inputs first and record the comparison method. Identify any needed Kit or image support.
- [ ] Review the result with OS. Record the actual image readings when available. Keep installed window and account isolation checks in T853.

## Log

- 2026-12-23T18:17Z started
- 2026-12-23T18:18Z Using the T880 controller and Kit reader at 2dd3040c0 in scratch. The worker timestamps units separately and skips unchanged publications. Public output alone does not identify the interval of the counters. Comparing a clock observation inside the generated replay with ordinary external timestamps. No installed-app helper or real account input.
- 2026-12-23T18:20Z The generated Linux arm64 comparison produced 14 controller publications and 23 rows with the original public source. A separate scratch run observed the worker timestamps. Idle, two busy units, a reset, a restart, missing measurements and three exits matched.
  - Using the actual interval gave zero CPU difference at six decimals and zero memory difference. Waiting through two unchanged readings made a receipt-based calculation differ by about 0.67 core. Replaying at the normal one-second pause.
- 2026-12-23T18:22Z At a one-second pause the unmodified reader delivered 14 publications and 23 rows in 15.2 s. Idle, busy, three missing measurements, one restart, one reset and three exits had no row count, missing state or memory difference. A separate generated clock observation found zero difference at six decimals for 17 CPU comparisons.
  - The unmodified source had a 0.358 core difference after a 257 ms external delay. Across two unchanged polls the notification gap reached 3032 ms and a receipt-based comparison differed by 0.663 core. Treat intervals that cannot be reconstructed as inconclusive.
  - The standalone generated replay with the unchanged reader passed 103 checks. Reproduce with bash build/t961/run portable public. The first portable renderer kept a test channel alive. The revised runner drains its scheduler and exits. No installed session or OS handoff. The method is in build/t961/README.md.
- 2026-12-23T18:22Z checked: Show a known idle interval, two busy units of one app, a restart and a missing reading through the real controller. Determine whether a difference comes from the sampling interval or an incorrect calculation.
- 2026-12-23T18:22Z blocked: Waiting for Apps review before OS handoff. Exact image intervals need evidence of Kit sample boundaries. OS owns the installed session in T853.
- 2026-12-23T18:25Z Reviewed the controller comparison and Kit’s clock. Each unit is timed at the read. A notification can skip unchanged polls. Memory counts anonymous, kernel and shared memory.
  - Asked OS and Kit how to bound a steady workload on the T853 image. Keep ambiguous intervals inconclusive. The 103 portable checks use generated inputs only.
- 2026-12-23T18:25Z blocked: Waiting for Kit and OS on the interval check and controlled T853 workloads. The generated check cannot verify a signed-in image.
- 2026-12-23T18:43Z Kit confirmed the memory fields and proposed a second clock during T853. Asked OS to capture usage_usec for the two units every 100 ms with a monotonic timestamp. Bound the possible CPU rates by readings on either side of each endpoint, accounting for multiple cores and restarted units.
