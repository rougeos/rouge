---
id: T2517
title: Desktop: what keeps the main thread busy as an item of the dock changes
status: in-progress
owner: t2414-reader-press
area: kit
created: 2026-12-29
updated: 2026-12-29T02:24Z
---

## Goal

As the dock's item for Mail changes (it opens, or gets its red mark), the main thread of the desktop's program is busy for 0.3 to 0.8 s. Whoever asks that program something meanwhile waits: a check's reading of the tree took 0.6 to 1.1 s.

Seen on hosted runners, which draw in software (gh-52422038411, gh-52422057833). How it is on a machine with a graphics processor is not known.

First a profile on a hosted runner: what the thread does in that time, which part of it is drawing and which is not. What is not drawing is ours to repair.

## Done when

- [ ] A profile says what the main thread does as an item of the dock changes, drawing and the rest apart, on both processors
- [ ] What is not drawing is repaired, or it is said why it stays, with the times before and after

## Log

- 2026-12-29T02:24Z The first profile runs: gh-52432736976 (x86_64). It samples where the main thread is, each few milliseconds of its own time, while the item opens and gets its mark, with and without a check that reads meanwhile.
