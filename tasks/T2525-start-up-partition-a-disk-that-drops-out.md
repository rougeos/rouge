---
id: T2525
title: Start-up partition: a disk that drops out and comes back is not checked a second time
status: queued
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T03:08Z
---

## Goal

At a start each start-up partition is checked before it is mounted. When a disk drops out and comes back in the same start, its partition is mounted again without a second check.

Seen in an outside reading of the installation beside another system (T1619), by reading and not by a trial. It is older than that work.

Find out first whether it happens with the real systemd, and what a person can lose by it. Then decide whether the check has to run again, or whether it is enough to leave such a partition read-only until the next start.

## Done when

- [ ] A trial in a virtual machine shows what happens when a disk drops out and comes back in one start
- [ ] What is done about it is decided and written in os/docs/install.md, or the task is closed with the reason
