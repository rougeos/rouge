---
id: T1519
title: Kernel: a program may ask for a faster core, on every computer
status: queued
owner: os-coordinator
area: os
created: 2026-12-25
updated: 2026-12-26T02:28Z
parent: T1513
---

## Goal

A program can ask the generic kernel for a faster core, as it can on the Mac's.

A processor with slow and fast cores puts a thread that has had little to do on a slow one, at a low speed. On the laptop, where the kernel lets a thread ask for speed (T1513), the compositor's drawing thread then draws a moving window at the screen's full rate, at no cost at rest.

Newer PC processors have slow and fast cores too.

## Done when

- [ ] CONFIG_UCLAMP_TASK is in the generic kernel on both architectures, and the kernel check names it
- [ ] It comes with the kernel's next version, not as a build of its own

## Log

- 2026-12-26T02:00Z CONFIG_UCLAMP_TASK is committed on base/clock (local), in the configuration check of both architectures. Not built.
- 2026-12-26T02:28Z base/clock is on top of base/next-1226 and in its full run (51883979690): the kernel is built anew there. The kernel has no newer version than 7.4 yet, so it does not wait for one. It lands alone, after the batch.
