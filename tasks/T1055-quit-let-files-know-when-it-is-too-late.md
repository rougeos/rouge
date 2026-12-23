---
id: T1055
title: Quit — Let Files know when it is too late to start the first transfer
status: queued
owner: t486-app-lifetime
area: kit
created: 2026-12-23
updated: 2026-12-23T21:21Z
parent: T858
---

## Goal

Files can be checking its source folder while its queue is empty. Explicit Quit can then see no unfinished work and accept. Before onClosing reaches the worker, Files can finish the folder check and publish its first transfer. setUnfinishedWork returns no answer about whether Quit already won.

In T1053, holding the closing event after a modeled acceptance let both a real copy and a same-volume move commit. A refusal before dispatch prevented both. The interval on a running desktop has not been measured. The Files transfer UI is still in design.

Please provide a public way to order a first work announcement against an explicit Quit so Files knows whether it can start work. Preserve D524 and the distinction between closing a browser and quitting.

## Done when

- [ ] Agree on the smallest interface with Apps. Cover an explicit Quit accepted before the first announcement, one deferred by existing work and a later announcement after canceling Quit. A separate status read before registering would leave a gap.
- [ ] Check the actual worker and host boundary on both Linux architectures. Confirm that accepting Quit cannot silently allow a subsequent first job, that force quit still works and that ordinary window close remains separate.

## Log

- 2026-12-23T21:21Z assigned: t486-app-lifetime
