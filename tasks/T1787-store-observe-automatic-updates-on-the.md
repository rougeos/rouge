---
id: T1787
title: Store — Observe automatic updates on the installed desktop
status: done
owner: Store integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T22:44Z
parent: T1786
---

## Goal

OS will run the T1642 comparison on a disposable test account with desktop 30. Give the operator a bounded read-only way to record what the Store can tell before and after an open app closes or the desktop reports idle.

The observer reads List and Watch only. Keep only observations of the selected test app, its relevant jobs and timing. Make no changes to apps, accounts, settings, activity or the desktop.

## Done when

- [x] Check the reader on generated service replies. Verify that the two readers agree, a missing or truncated observation stays unknown and the check ends on its own. Send the operator instructions with verified file digests.
- [x] Compare the installed results for closing the app and leaving it open while idle. Separate the service’s observed behavior from what the Store can infer about the reason.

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
- 2026-12-26T22:44Z unblocked: OS returned the test PC recordings for exit and idle. Checking the matching List and Watch events.
- 2026-12-26T22:44Z Read all three recordings from the test PC on desktop 30. The automatic job started 27.895 seconds after List first reported no open build. It installed build 2 for installation 1. The next List found no update and no need to restart.
  - With build 1 still open, the two idle readers agreed on all four phases. The job started 1.047 seconds after the independently recorded idle signal. The new build was installed, the running build stayed at 1 and the restart indication remained true.
  - OS shortened the idle delay to one minute after twelve minutes without the expected event. T1818 covers the missing signal when sleep is disabled. The idle recordings stop after the final matching readings. No deadline result is inferred from them.
- 2026-12-26T22:44Z checked: Compare the installed results for closing the app and leaving it open while idle. Separate the service’s observed behavior from what the Store can infer about the reason.
- 2026-12-26T22:44Z done

## Result

The installed service ran both updates automatically. Only the still-open old build needed a restart. The Store can report the current builds and job. List and Watch alone cannot establish what triggered an update.

This was an installed service check with a shortened idle delay. The packaged Store window and the fix for computers set never to sleep need separate checks.
