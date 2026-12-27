---
id: T2180
title: Files — Check the List opening deadline independently of disk speed
status: in-progress
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T19:50Z
parent: T1133
---

## Goal

Kit reported two intermittent failures in the List first frame check, one in the joint 44 run on x86_64. A real file lookup can take longer than the 16 ms that List waits before it opens without details.

Make the Files test control when that deadline expires. Keep the actual opening behavior and application sources unchanged. The test must still catch a missing deadline and incorrect details.

## Done when

- [ ] Check a first frame with current sizes and dates after the edit and rename even when the disk is slow. Preserve the held batch, delayed indicator, stale result and tall window checks.
- [ ] With a held read, show that the window waits until 16 ms and no longer. Confirm that dropping the deadline fails the test. Run the focused check repeatedly and give the change to Kit for both Linux architectures.

## Log

- 2026-12-27T19:50Z started
