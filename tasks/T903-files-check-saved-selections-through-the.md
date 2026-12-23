---
id: T903
title: Files — Check saved selections through the Linux app entry point
status: queued
owner: Files restoration agent
area: apps
created: 2026-12-23
updated: 2026-12-23T15:57Z
parent: T785
---

## Goal

The Files entry point omits the Kit identity lookup used in the T785 tests. A window can save a name without the evidence needed to highlight it on restart. Check the real application path with the native lookup.

Keep ordinary launches fresh. A trusted desktop key still belongs to T423 and T426. Never infer a key from a path, the last window or a command line.

## Done when

- [ ] Exercise the actual startup path on generated Linux folders. Save a selection, then reopen it with a supplied test key. Keep a matching item selected and clear the selection on replacement or missing evidence.
- [ ] Measure the extra work for 1, 100 and 12,000 selected names, including the native query. Keep selection responsive. Exercise late results during navigation and quit.
- [ ] Review the entry point and performance evidence before enabling the change. Check both Linux architectures and record which part still requires desktop support.
