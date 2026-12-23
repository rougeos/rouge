---
id: T961
title: Task Manager — Compare a live reading with the session counters
status: queued
owner: Apps measurement agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:15Z
parent: T506
---

## Goal

Prepare the read-only part of the image check for T853. Use the real Task Manager controller and Kit T788 with a generated session first. Compare what the controller returns with the counters covering the same interval. Include an installed app, a desktop app and the exit of one of them.

Only report counts, differences and timing. Keep app identities and private information out of the report. The OS coordinator controls the image and the signed-in test account.

## Done when

- [ ] Show a known idle interval, two busy units of one app, a restart and a missing reading through the real controller. Determine whether a difference comes from the sampling interval or an incorrect calculation.
- [ ] Give OS a bounded read-only check that works without a window or a new service. Exercise it with generated inputs first and record the comparison method. Identify any needed Kit or image support.
- [ ] Review the result with OS. Record the actual image readings when available. Keep installed window and account isolation checks in T853.
