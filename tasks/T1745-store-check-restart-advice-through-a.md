---
id: T1745
title: Store — Check restart advice through a real app exit
status: in-progress
owner: Store integration agent
area: apps
created: 2026-12-26
updated: 2026-12-26T17:57Z
parent: T1652
---

## Goal

Keep a Store page open while a generated app is updated and the earlier build exits. Use the installed service from T1448 to compare what is running with what the page says. T1652 covers controller checks on both architectures.

Use only a disposable TEST account and generated local material. Prepare the check first if the available image predates T1448.

## Done when

- [ ] Check the app build on each side of an update and exit. Compare the mark from Watch with List, and the restart advice in two readers. Record how many local and remote calls are made.
- [ ] Verify on the installed service and report the tested revision, the exact result and any limitations. Verify shutdown and leave an offline replay.

## Log

- 2026-12-26T17:56Z started
- 2026-12-26T17:57Z Three sealed arm64 TEST disks are present. Service sources at d79f98b54, 6ee84a9be and 9ce7eb480 lack open_mark. The earlier T1708 disk is no longer sealed locally and its source also predates T1448. No clone, download or boot. Preparing the controller replay offline against 6a2afeb7e.
