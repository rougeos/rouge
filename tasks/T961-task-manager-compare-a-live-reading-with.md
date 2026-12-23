---
id: T961
title: Task Manager — Compare a live reading with the session counters
status: in-progress
owner: Apps measurement agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:20Z
parent: T506
---

## Goal

Prepare the read-only part of the image check for T853. Use the real Task Manager controller and Kit T788 with a generated session first. Compare what the controller returns with the counters covering the same interval. Include an installed app, a desktop app and the exit of one of them.

Only report counts, differences and timing. Keep app identities and private information out of the report. The OS coordinator controls the image and the signed-in test account.

## Done when

- [ ] Show a known idle interval, two busy units of one app, a restart and a missing reading through the real controller. Determine whether a difference comes from the sampling interval or an incorrect calculation.
- [ ] Give OS a bounded read-only check that works without a window or a new service. Exercise it with generated inputs first and record the comparison method. Identify any needed Kit or image support.
- [ ] Review the result with OS. Record the actual image readings when available. Keep installed window and account isolation checks in T853.

## Log

- 2026-12-23T18:17Z started
- 2026-12-23T18:18Z Using the T880 controller and Kit reader at 2dd3040c0 in scratch. The worker timestamps units separately and skips unchanged publications. Public output alone does not identify the interval of the counters. Comparing a clock observation inside the generated replay with ordinary external timestamps. No installed-app helper or real account input.
- 2026-12-23T18:20Z The generated Linux arm64 comparison produced 14 controller publications and 23 rows with the original public source. A separate scratch run observed the worker timestamps. Idle, two busy units, a reset, a restart, missing measurements and three exits matched.
  - Using the actual interval gave zero CPU difference at six decimals and zero memory difference. Waiting through two unchanged readings made a receipt-based calculation differ by about 0.67 core. Replaying at the normal one-second pause.
