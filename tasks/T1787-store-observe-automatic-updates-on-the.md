---
id: T1787
title: Store — Observe automatic updates on the installed desktop
status: in-progress
owner: Store integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T20:58Z
parent: T1786
---

## Goal

OS will run the T1642 comparison on a disposable test account with desktop 30. Give the operator a bounded read-only way to record what the Store can tell before and after an open app closes or the desktop reports idle.

The observer reads List and Watch only. Keep only observations of the selected test app, its relevant jobs and timing. Make no changes to apps, accounts, settings, activity or the desktop.

## Done when

- [ ] Check the reader on generated service replies. Verify that the two readers agree, a missing or truncated observation stays unknown and the check ends on its own. Send the operator instructions with verified file digests.
- [ ] Compare the installed results for closing the app and leaving it open while idle. Separate the service’s observed behavior from what the Store can infer about the reason.

## Log

- 2026-12-26T20:54Z OS will run the observer on the test PC after the Files checks. Observe closure first. Leave the app open and the desktop idle in a second run. OS will note the time the session becomes idle independently.
- 2026-12-26T20:57Z started
- 2026-12-26T20:58Z Preparing the read-only observer against Kit at 0fac40097. Two independent Lists share one Watch. A selected Store page also asks Access, so this operator check uses public Kit reads directly. T1786 separately covers the Store controllers.
