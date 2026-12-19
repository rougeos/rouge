---
id: T235
title: Lab tools: a changed host key was taken for a dead machine and the power was cut
status: in-progress
owner: agent
area: os
created: 2026-12-19
updated: 2026-12-19T02:25Z
---

## Goal

The lab's update tool never cuts power to a machine that is running: a changed SSH host key is told apart from a machine that does not answer

## Done when

- [ ] lab/update.sh and lab/ssh.sh tell 'host key changed' from 'no SSH', say which, and never power-cycle for the first; the expected change (the first start of a dev image, before its key is on the disk) is handled without a person
- [ ] Rehearsed in QEMU as the tool's header describes, with the result in the task's log

## Log

- 2026-12-19T02:25Z started
