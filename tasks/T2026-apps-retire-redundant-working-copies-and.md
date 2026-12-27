---
id: T2026
title: Apps — Retire redundant working copies and measure file event memory
status: in-progress
owner: Apps coordinator
area: apps
created: 2026-12-27
updated: 2026-12-27T10:31Z
parent: T1873
---

## Goal

The Apps reservation covers 327 linked checkouts, including finished work. Check the individual folders with the shared tool. Reduce file indexing load where a clean copy is no longer needed and measure what happens to memory.

Keep every active worktree, design input, unmerged change, branch and item that needs inspection. Use the standard checks for each removal.

## Done when

- [ ] Record the current footprint and protect active designs and input folders. Replace the blanket reservation with specific holds. Use the shared inventory to check the rest.
- [ ] Remove only confirmed, finished, redundant Apps worktrees in small batches. Verify branch and design preservation, remaining holds and before and after measurements.

## Log

- 2026-12-27T10:31Z started
- 2026-12-27T10:31Z At the first reading, the file event service used 5,484 MiB including compressed memory. Pressure was normal. There were 707 worktrees across the project. I saved the branch tips, the worktree list and the current Apps board before narrowing any holds.
