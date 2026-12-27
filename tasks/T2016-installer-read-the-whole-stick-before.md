---
id: T2016
title: Installer: read the whole stick before the disk is erased
status: queued
owner: os-coordinator
area: os
created: 2026-12-27
updated: 2026-12-27T09:14Z
parent: T1759
---

## Goal

The installer reads everything it is going to copy from the stick before it erases the disk.

Today a stick whose flash has gone bad is found out only while the system is being copied. The disk is empty by then, and the person has neither the old system nor the new one.

The check covers whichever system is to be installed, the stick's own or the one for Nvidia cards. It can run from the moment the stick starts, while the person answers the setup's questions, so that nobody waits for it.

## Done when

- [ ] A stick with one damaged file, in either system, is refused before anything is written, and says that it must be made again
- [ ] The check runs while the person answers the questions; the time it adds after that is measured on a slow stick
- [ ] It works with 1 GiB of memory
