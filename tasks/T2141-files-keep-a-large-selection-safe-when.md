---
id: T2141
title: Files — Keep a large selection safe at the open file limit
status: queued
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T17:08Z
parent: T2031
---

## Goal

Try the selection step before the T2138 copy. Keep the original choice through admission or refuse it. Use a generated limit on simultaneously open files and compare the cost of individual and grouped Kit holds. Do not change the process limit.

No real media, I/O, product or design changes. Do not adopt a limit or retry policy.

## Done when

- [ ] Demonstrate partial failure, closing during acquisition, two concurrent selections and a replaced entry. No later selection may inherit an earlier item. Account for all acquired holds and any copies started.
- [ ] Document a bounded approach with counts, a minimal replay and any Kit gap. Distinguish selecting an item from acquiring it by name later.

## Log

- 2026-12-27T17:08Z reworded the title; it was: Files — Keep a large selection safe when the disk runs out of handles
