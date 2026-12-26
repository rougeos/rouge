---
id: T1479
title: Files — Bound the work to correct a changed size during a full reading
status: in-progress
owner: Files listing agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:40Z
parent: T1133
---

## Goal

T1403 showed that an edit can arrive after the first group finishes. Find a way for two Files readers to share the full reading without restarting a large directory on every edit. Keep visible rows responsive. This is a private data trial ahead of the List design.

## Done when

- [ ] Use generated files directly under one private test folder and the existing directory cache and watch. Compare one edit, a burst to earlier groups and a steady writer against a fresh reading. Measure duplicate calls, time to the visible rows and time until both readers agree after the writer stops.
- [ ] Check interruption and departure. Bound repeated work and identify any event the existing interface cannot express. Leave UI, design, persistence and production APIs alone. Keep reproducible evidence and a concrete recommendation for the caller or Kit.

## Log

- 2026-12-24T13:40Z started
