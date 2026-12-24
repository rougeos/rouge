---
id: T1352
title: Store — Replay the image test against the shared job controllers
status: in-progress
owner: Store and Settings agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:09Z
parent: T1349
---

## Goal

The disposable image test landed on the ninth build. The next build changes how updates and pending requests are shared. Check that the same guest can still use the Store through the controller APIs as they will ship.

Keep the guest inputs and expected results fixed. Use generated socket replies exclusively. OS T1335 keeps its verified ninth build pin.

## Done when

- [ ] Combine the exact reviewed Store changes through T1344 and the main T1349 test in a private tree. Compare every outcome and method sequence with the ninth build using the pinned workspace and the same offline cases.
- [ ] Check the read-only comparison for T1330 on that tree. Show whether a second observer can watch all three writes without issuing its own operation. Report any incompatibility with a small replay before changing shipping code.

## Log

- 2026-12-24T09:09Z started
- 2026-12-24T09:09Z The ninth build test entry is identical to the reviewed T1349 source. The three Store changes apply only to two existing controllers, one new update controller and one test file. Replaying the unchanged socket cases on both trees before adding any observer.
