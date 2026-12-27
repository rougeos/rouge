---
id: T1962
title: Files — Save grouping and sorting together through a restart
status: in-progress
owner: Files preferences agent
area: apps
created: 2026-12-27
updated: 2026-12-27T05:17Z
parent: T1957
---

## Goal

Extend the private Files trials in T1929 and T1957. Check whether two windows can save independent choices without losing a newer change in the other window. Use generated folders and a temporary SQLite database. Leave the storage design and visible controls open.

## Done when

- [ ] Use two windows and a new process to check the order and groups on a restored visit and on a fresh visit. Include the Applications preset, an explicit None and a reset.
- [ ] Interrupt a write between the visit and the saved preference. Verify that both changes roll back, that stale callbacks cannot overwrite a newer visit and that the next edit succeeds.

## Log

- 2026-12-27T05:17Z started: Combine the two earlier models in a private SQLite trial. Check interrupted saves as well as restart.
