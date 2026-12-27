---
id: T2007
title: Apps — Measure the cost of keeping a whole board for area notifications
status: in-progress
owner: Apps listener reviewer
area: apps
created: 2026-12-27
updated: 2026-12-27T08:32Z
parent: T1873
---

## Goal

Six active area subscriptions read the full board even after T1880. Measure whether keeping less of each task in memory would help. Use isolated generated tasks, including mixed area and named subscriptions. Keep the working tool and all live subscriptions intact.

## Done when

- [ ] Compare the current tool and a small private alternative for memory and time with a board of the current scale. Include tasks changing area, unread messages, named tasks outside the area, partial writes, quiet and rollback.
- [ ] Repeat the measurement and show Kit any material saving with the limits of the example.

## Log

- 2026-12-27T08:32Z started: Inspect the listener’s cached records. Compare current and reduced readers in separate processes on the same generated inputs.
