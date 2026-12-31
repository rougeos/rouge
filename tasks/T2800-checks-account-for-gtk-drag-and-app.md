---
id: T2800
title: Checks — Account for GTK drag and app launches missed in five runs
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T18:54Z
parent: T2600
---

## Goal

The summary of Kit run 52785374414 on main reported six checks on each processor with no verdict in five consecutive runs. T2668 already covers the external disk case. Track the other five here.

Files relies on drag-out.gtk. The job skipped it because GTK was unavailable. T1627 recorded a working GTK 4 trial on arm64.

The hosted machine also skipped launches.private-tmp.real, launches.serving.chroot, launches.serving.chroot-sandbox and launches.serving.own-namespace. Check what the existing image and framework runs already cover before scheduling anything new.

## Done when

- [ ] For each check on both architectures, link a current run that exercises it or identify what prevents a verdict and who owns the remaining work.
- [ ] Show where the next change to Files drag or app launching will exercise each case. Keep missing coverage visible in the workflow report.

## Log

- 2026-12-30T18:54Z assigned: kit-coordinator
