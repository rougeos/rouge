---
id: T1383
title: Apps — Retire finished work folders with the shared tool
status: done
owner: Apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T10:23Z
parent: T118
---

## Goal

The Apps queue has accumulated working copies from prior runs. T1275 measured the cost to the editor and the system index. Identify the folders that belong to finished Apps work and use the new tool on the eligible ones.

Leave active reviews, unmerged changes and worktrees of uncertain ownership alone. Keep branches and reusable test material.

## Done when

- [x] Record the count and measured size before and after, and why other Apps folders remain. Confirm current tasks and previews still have their working copies.

## Log

- 2026-12-24T10:12Z started
- 2026-12-24T10:13Z The first review took about 44 seconds and found 247 Apps worktrees. Sixteen were eligible, ten needed review and 221 were held. A temporary entry reserving the Apps coordinator’s folders for this review accounts for 217 of the holds. Checking completed tasks separately without relaxing the tool’s own exclusions.
- 2026-12-24T10:17Z Of 73 completed folders worth checking, 46 have ignored material the tool would preserve and two still match a protected prefix. All 25 eligible copies have a matching branch at the exact tip. Some are older versions landed by picking changes, so the branches must stay.
  - Using the shared tool for those 25 only. It rechecks each before removal. No overrides.
- 2026-12-24T10:23Z The shared tool removed exactly the 25 reviewed copies. They occupied 1,523,864 KiB in the directory measurement before removal and zero afterward. Shared storage can reduce the space freed.
  - The other 222 original paths all remain, including the 66 tied to tasks still open and all previews. The 25 branch tips are unchanged.
  - The new count is 224 including two new reviews. Ten still need inspection and 214 remain protected. The original reservation is back.
- 2026-12-24T10:23Z checked: Record the count and measured size before and after, and why other Apps folders remain. Confirm current tasks and previews still have their working copies.
- 2026-12-24T10:23Z done

## Result

Retired 25 finished copies with the shared tool. All other original working copies and every branch remain.
