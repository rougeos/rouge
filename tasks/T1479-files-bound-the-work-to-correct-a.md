---
id: T1479
title: Files — Bound the work to correct a changed size during a full reading
status: in-progress
owner: Files listing agent
area: apps
created: 2026-12-24
updated: 2026-12-26T11:57Z
blocked: Paused for the requested Onboarding review after a failed single-edit comparison. Burst, steady writer and interruption trials remain.
parent: T1133
---

## Goal

T1403 showed that an edit can arrive after the first group finishes. Find a way for two Files readers to share the full reading without restarting a large directory on every edit. Keep visible rows responsive. This is a private data trial ahead of the List design.

## Done when

- [ ] Use generated files directly under one private test folder and the existing directory cache and watch. Compare one edit, a burst to earlier groups and a steady writer against a fresh reading. Measure duplicate calls, time to the visible rows and time until both readers agree after the writer stops.
- [ ] Check interruption and departure. Bound repeated work and identify any event the existing interface cannot express. Leave UI, design, persistence and production APIs alone. Keep reproducible evidence and a concrete recommendation for the caller or Kit.

## Log

- 2026-12-24T13:40Z started
- 2026-12-24T13:42Z The T1403 public listing can stay identical after an edit to a completed group. T1466 confirmed that readers still attached receive the update. I will test a shared pass in groups of 24 with a small set of changed names and a fixed limit on repeat requests.
  - The comparison will use the existing watcher, a private observation of invalidation and an independent read of the same flat directory. No full sort or preview is involved.
- 2026-12-26T11:57Z The interrupted 12,000-file pilot completed both controls. The first single edit left one stale size in both readers. All 32 notifications concerned other names, so the caller repeated no requests. The assertion stopped the pilot before the burst and steady cases.
  - Saved the scripts and original output. The watcher timing still needs investigation before drawing conclusions.
- 2026-12-26T11:57Z blocked: Paused for the requested Onboarding review after a failed single-edit comparison. Burst, steady writer and interruption trials remain.
