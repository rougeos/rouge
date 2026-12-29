---
id: T2525
title: Start-up partition: a disk that drops out and comes back is not checked a second time
status: done
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T17:00Z
---

## Goal

At a start each start-up partition is checked before it is mounted. When a disk drops out and comes back in the same start, its partition is mounted again without a second check.

Seen in an outside reading of the installation beside another system (T1619), by reading and not by a trial. It is older than that work.

Find out first whether it happens with the real systemd, and what a person can lose by it. Then decide whether the check has to run again, or whether it is enough to leave such a partition read-only until the next start.

## Done when

- [x] A trial in a virtual machine shows what happens when a disk drops out and comes back in one start
- [x] What is done about it is decided and written in os/docs/install.md, or the task is closed with the reason

## Log

- 2026-12-29T16:14Z started
- 2026-12-29T16:17Z started
- 2026-12-29T16:41Z Tried in a virtual machine. Proposed: no change. Nothing built; for the coordinator to decide.
- 2026-12-29T17:00Z checked: A trial in a virtual machine shows what happens when a disk drops out and comes back in one start
- 2026-12-29T17:00Z checked: What is done about it is decided and written in os/docs/install.md, or the task is closed with the reason
- 2026-12-29T17:00Z Closed: it does not happen. Tried in a virtual machine 32 times: when a start-up partition drops out and comes back, it is not mounted again until the next start. So nothing is written to a partition that was not checked, and one that was changed meanwhile is left alone.
  - What a person notices: updates wait until the computer has been restarted. The limit that brings this about stays, since it also keeps a check that hangs from holding up the start.
- 2026-12-29T17:00Z done
