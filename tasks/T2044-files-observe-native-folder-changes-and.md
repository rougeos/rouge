---
id: T2044
title: Files — Observe native folder changes and release idle watches on close
status: queued
owner: apps-native-folders
area: apps
created: 2026-12-27
updated: 2026-12-27T12:10Z
parent: T2029
---

## Goal

T2029 used generated event spacing. Use native folder notifications on small disposable folders to measure what reaches the current cache during real changes. The session keeps idle watches after a window closes. T2031 will need to release those watches for one disk while keeping Home live.

Compare the current behavior with the T2029 private delay only if this is cheap. Do not touch a real external disk or any personal files.

## Done when

- [ ] Measure notifications, spacing and listing reads in a quiet interval and a small burst of edits. Check the final listing with a direct read.
- [ ] Stop one cache during activity and confirm its watches drain while the other still gets changes. Record limits, how to replay and what Linux must verify.
