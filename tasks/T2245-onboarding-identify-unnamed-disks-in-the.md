---
id: T2245
title: Onboarding — Identify unnamed disks in the installer warning
status: queued
owner: apps-disk-warning
area: apps
created: 2026-12-27
updated: 2026-12-27T23:32Z
parent: T497
---

## Goal

OS T2185 now supplies a disk identifier with each Windows warning. Repeat T2242 against dc347a933 using the two new simulated disks. Confirm that only the affected rows are presented even with a stale or reordered list.

Use generated data and the installer stand-in only. Leave the preview and operating system untouched.

## Done when

- [ ] Exercise both unnamed drives and only the second with the stand-in. Check all three warning codes. Identify rows solely by Disk.id, even when the order changes. Keep journal text out of the modeled screen.
- [ ] Exercise one refresh that resolves a missing row and one that requires a new plan. Repeat the confirmation and changed-disk cases. Show which results come from modeled list changes. Leave a reproducible trial.
