---
id: T1268
title: Store — Stop only the installation the person chose
status: queued
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:58Z
parent: T851
---

## Goal

Carry a personal installation from the Store request through Cancel. T1256 found that checking for a Store actor would miss every personal request. An app name, a matching source or a personal job alone cannot stand in for the job the service acknowledged.

Keep this to one installation and generated Kit replies. No live request, design change, group cancellation or decision on other callers’ jobs.

## Done when

- [ ] Send Cancel only once for the acknowledged job while it waits, prepares or downloads. Check two different jobs for the same app, a new page, a refreshed list before render and two readers. A late action must not cancel another job.
- [ ] Try installation starting just ahead of Cancel, a lost reply and a job that leaves the list. Keep the service outcome and the action reply separate. Prove that disconnection, cancellation and leaving the page never repeat an install or cancel by themselves.
