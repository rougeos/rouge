---
id: T2601
title: Apps — Retire six finished test disks and measure available space
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-29T11:31Z
parent: T118
---

## Goal

The OS coordinator flagged limited build space. The lead coordinator approved removing only the disposable disk copies from T1460, T1463, T1464, T1471, T1475 and T1478. Keep all trial evidence.

## Done when

- [ ] Check that all six tasks are done, that no process holds the disks and that no other trial uses them as a backing file.
- [ ] Retire just the six disk copies, preserve the other files and report the measured change in free space.

## Log

- 2026-12-29T11:31Z started: Lead approved these six disk copies alone. All six tasks are done. They total 34.97 GB before accounting for shared blocks. Checking references and open handles before removal.
