---
id: T1471
title: Files — Measure live transfer rates while a test disk is busy
status: in-progress
owner: Transfer measurements agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:25Z
parent: T1462
---

## Goal

In T1447 Home shared the copies and temporary copies finished in less than a tenth of a second. Get several seconds of real write reports from the installed copy helper with the reviewed T1462 meter. Exercise overlapping transfers if the existing reader permits it.

## Done when

- [ ] Use only generated files in a disposable, isolated arm64 test account. Copy from its temporary memory volume to its own Home through the installed helper, with a bounded write rate on the disposable virtual disk. No new mounts, device access, grants, machine configuration or display changes. Leave the input disk and other guests alone.
- [ ] Compare byte counts, elapsed time, rates per copy and together, the time before the first reading and any final wait. Verify contents and source retention and report what the setup omits. Keep an offline replay. Stop the single private guest and verify it stopped.

## Log

- 2026-12-24T13:25Z started
