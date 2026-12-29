---
id: T2601
title: Apps — Retire six finished test disks and measure available space
status: done
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-29T11:39Z
parent: T118
---

## Goal

The OS coordinator flagged limited build space. The lead coordinator approved removing only the disposable disk copies from T1460, T1463, T1464, T1471, T1475 and T1478. Keep all trial evidence.

## Done when

- [x] Check that all six tasks are done, that no process holds the disks and that no other trial uses them as a backing file.
- [x] Retire just the six disk copies, preserve the other files and report the measured change in free space.

## Log

- 2026-12-29T11:31Z started: Lead approved these six disk copies alone. All six tasks are done. They total 34.97 GB before accounting for shared blocks. Checking references and open handles before removal.
- 2026-12-29T11:36Z The full disk reference scan reached the shared checkout collection. The scan has run four minutes across 610 worktrees and the other build folders. The six copies have no open handles and no backing files of their own.
- 2026-12-29T11:39Z Checked 25 QCOW images across build folders. One references another image, and none depends on the six retired disks. No open handles on the targets.
- 2026-12-29T11:39Z checked: Check that all six tasks are done, that no process holds the disks and that no other trial uses them as a backing file.
- 2026-12-29T11:39Z Removed only the six approved disk files after rechecking for open handles. Available space rose from 118.8319 GiB to 125.1068 GiB. All 349 other files retained their sizes and timestamps. Reported the result to OS and the lead.
- 2026-12-29T11:39Z checked: Retire just the six disk copies, preserve the other files and report the measured change in free space.
- 2026-12-29T11:39Z done

## Result

Retiring six disposable disks freed 6.27 GiB on the shared volume. All trial evidence was kept. The sum of disk sizes was 34.97 GB because copies can share storage.
