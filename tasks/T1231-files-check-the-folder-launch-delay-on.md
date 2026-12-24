---
id: T1231
title: Files — Check the folder launch delay on Linux
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:43Z
parent: T1227
---

## Goal

In T1227, closing a folder watcher on the Mac sometimes took longer than reading the folder. Compare the same actual Files launch calls on Linux before deciding whether the target OS needs a change.

Keep the 500 ms Kit wait and existing validation unchanged. Use generated data, existing binaries and a single bounded local run.

## Done when

- [ ] Repeat the 12,000 and 48,000 entry cases on a guest filesystem. Distinguish a Linux filesystem from a mapped host folder. Check the final browser state and give comparable readings for waiting, listing, sorting and releasing watches.
- [ ] Report which size reached the time limit, whether a watcher dominated, how cache hits affected the result, and what to address first. Keep compositor focus separate.

## Log

- 2026-12-24T04:43Z started
