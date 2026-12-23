---
id: T953
title: Files — Measure the cost of showing many transfers at once
status: in-progress
owner: Files transfer agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:03Z
parent: T797
---

## Goal

A person copying hundreds of small files should still be able to use Files. T930 counted 257 notifications for 256 queued jobs. Find out what it costs to keep the compact view and transfer windows up to date.

Measure the queue with and without readers. Separate preparing the selection, doing the work, refreshing the list and computing speeds. Use a controlled producer so disk speed cannot hide time spent by Files.

## Done when

- [ ] Compare 1, 16, 256 and 1,000 jobs with no reader, one reader and several readers. Measure the time and count of reads, notifications, retained jobs and how long input would wait.
- [ ] Compare the cost of the host’s unfinished work summary with the cost of preparing a snapshot. Cover a conflict, cancellation and high frequency progress on two active copies.
- [ ] Rank any measured delays and propose the smallest change that preserves synchronous updates, speeds, identity, per-job actions and Quit. Track an actual fix separately.

## Log

- 2026-12-23T18:03Z started
