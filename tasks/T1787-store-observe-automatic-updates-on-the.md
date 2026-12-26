---
id: T1787
title: Store — Observe automatic updates on the installed desktop
status: in-progress
owner: Store integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T21:03Z
blocked: Waiting for OS on the test PC after T1710 and T1736. Check automatic starts, installed builds and open builds separately after exit and after idle.
parent: T1786
---

## Goal

OS will run the T1642 comparison on a disposable test account with desktop 30. Give the operator a bounded read-only way to record what the Store can tell before and after an open app closes or the desktop reports idle.

The observer reads List and Watch only. Keep only observations of the selected test app, its relevant jobs and timing. Make no changes to apps, accounts, settings, activity or the desktop.

## Done when

- [x] Check the reader on generated service replies. Verify that the two readers agree, a missing or truncated observation stays unknown and the check ends on its own. Send the operator instructions with verified file digests.
- [ ] Compare the installed results for closing the app and leaving it open while idle. Separate the service’s observed behavior from what the Store can infer about the reason.

## Log

- 2026-12-26T20:54Z OS will run the observer on the test PC after the Files checks. Observe closure first. Leave the app open and the desktop idle in a second run. OS will note the time the session becomes idle independently.
- 2026-12-26T20:57Z started
- 2026-12-26T20:58Z Preparing the read-only observer against Kit at 0fac40097. Two independent Lists share one Watch. A selected Store page also asks Access, so this operator check uses public Kit reads directly. T1786 separately covers the Store controllers.
- 2026-12-26T21:00Z Thirteen generated socket cases passed, including independent reads of both builds, a delayed answer overtaken by Watch, changed installation, sparse results, truncation and both deadlines. No service calls outside List and Watch. Adding the automatic setting and one bounded follow-up for an inconclusive reading.
- 2026-12-26T21:02Z Verified the standalone observer digest and 18 generated socket cases twice. Watch reports automatic updates on, off or unknown. After disagreement, truncation or an update not yet visible, a later identical heartbeat recovered both readers without another event. Persistent failure stopped after one follow-up pair. All sockets closed. OS must compare the actual close and idle markers independently with the selected app and same installation.
- 2026-12-26T21:02Z checked: Check the reader on generated service replies. Verify that the two readers agree, a missing or truncated observation stays unknown and the check ends on its own. Send the operator instructions with verified file digests.
- 2026-12-26T21:03Z I reproduced the standalone bundle from the public Kit reader at 0fac40097 and checked the manifest. All 18 generated cases passed, including a changed automatic setting, disagreement followed by a matching reading, and a silent service at the deadline.
  - OS has the instructions and digests. The test reads only List and Watch for three minutes on close and thirteen minutes for idle. OS will time each event separately.
- 2026-12-26T21:03Z blocked: Waiting for OS on the test PC after T1710 and T1736. Check automatic starts, installed builds and open builds separately after exit and after idle.
- 2026-12-26T21:03Z OS confirmed matching digests and reviewed the two allowed reads. It will return the observed events and times from the test PC.
