---
id: T1895
title: Files — Bound outstanding folder details across visits
status: in-progress
owner: Files cache agent
area: apps
created: 2026-12-27
updated: 2026-12-27T01:36Z
parent: T1882
---

## Goal

T1882 held 40 directory handles when 40 folders were visited before the first detail reads returned. Files does not use this reader in the visible List yet. Prepare a private change to the existing cache that limits outstanding reads across folders and drops waiting work when no reader remains.

Preserve a second reader, current results and existing listing capacity. Do not change the List design or settle T1133. Compare with the current thumbnail change in T1891.

## Done when

- [ ] Show the parent and a bounded version with two views and delayed reads across 40 visits. Check cancellation, a newer edit, a remaining reader and shutdown. Count handles and report how the current folder fares when the oldest reads finish in a different order.
- [ ] Keep a focused patch, tests and replay for review. Check Files types and relevant local tests if memory pressure permits. State what is unverified before connecting the reader.

## Log

- 2026-12-27T01:35Z started
- 2026-12-27T01:36Z T1882 held forty directory handles across forty visits. The existing per-folder guard limits one folder only. I will give detail reads their own three slots, keep one waiting turn per live folder and remove that turn when its last pending reader leaves. Listing reads keep their existing slots.
