---
id: T2026
title: Apps — Retire redundant working copies and measure file event memory
status: done
owner: Apps coordinator
area: apps
created: 2026-12-27
updated: 2026-12-27T10:40Z
parent: T1873
---

## Goal

The Apps reservation covers 327 linked checkouts, including finished work. Check the individual folders with the shared tool. Reduce file indexing load where a clean copy is no longer needed and measure what happens to memory.

Keep every active worktree, design input, unmerged change, branch and item that needs inspection. Use the standard checks for each removal.

## Done when

- [x] Record the current footprint and protect active designs and input folders. Replace the blanket reservation with specific holds. Use the shared inventory to check the rest.
- [x] Remove only confirmed, finished, redundant Apps worktrees in small batches. Verify branch and design preservation, remaining holds and before and after measurements.

## Log

- 2026-12-27T10:31Z started
- 2026-12-27T10:31Z At the first reading, the file event service used 5,484 MiB including compressed memory. Pressure was normal. There were 707 worktrees across the project. I saved the branch tips, the worktree list and the current Apps board before narrowing any holds.
- 2026-12-27T10:33Z The shared inventory took 77 seconds. It held 92 folders, flagged 206 for inspection and cleared 29. All 89 tied to open tasks or designs are held. I matched the 21 active preview branches. The blanket reservation is gone.
  - Only 13 of the 29 cleared copies are at commits reachable from main. I will check each for inputs, ignored files and finished work. Other areas are removing worktrees during the same interval.
- 2026-12-27T10:33Z checked: Record the current footprint and protect active designs and input folders. Replace the blanket reservation with specific holds. Use the shared inventory to check the rest.
- 2026-12-27T10:34Z The first two clean detached copies for T552 and T562 held 6,400 files. Their removal took 40 seconds with pressure normal and no change in swap writes at the two ends.
  - I checked all 11 remaining merged candidates for ignored files. Two have empty build directories. None contains ignored files. Each batch checks the current history and file list again.
- 2026-12-27T10:37Z Eight clean copies are gone. I checked the Git indexes of the 314 worktrees outside this removal set. They list 1,407,043 ordinary entries and omit 70,394 through 11 sparse checkouts.
  - The last three focused test copies checked out 1, 12 and 56 files. Keeping those checks sparse avoids creating 20,768 files. The Git monitors I checked hold no Apps worktrees.
- 2026-12-27T10:39Z Removed 13 clean worktrees in five batches, 61,211 files including the worktree pointers. The shared checks took 40 to 66 seconds per batch. None used an override.
  - I verified all 294 original Apps branch tips, all 314 remaining worktree paths and revisions, all 89 active or design copies, and all 21 preview branches. The private target file is byte-identical. All 206 inspection cases and 16 cleared copies with commits outside main remain.
  - Kit removed another 21 while I worked. Pressure stayed normal with no swap writes during this interval.
- 2026-12-27T10:40Z In all 95 readings from 10:32:55 to 10:40:03 UTC pressure was normal. Swap usage fell 184 MiB with zero new pages written. The file event service was still using one core and 5,613 MiB including compressed memory, up from 5,484 MiB before the survey.
  - There is no measured immediate memory saving from removing copies. Other areas were active at the same time. I shared the readings and the cost of rechecking each folder with OS and Kit.
- 2026-12-27T10:40Z checked: Remove only confirmed, finished, redundant Apps worktrees in small batches. Verify branch and design preservation, remaining holds and before and after measurements.
- 2026-12-27T10:40Z done

## Result

Retired 13 merged worktrees and preserved every branch and active preview. Of 314 remaining, 92 stay protected, 206 need inspection and 16 are outside the history of main. No system service was stopped.

For focused checks, using sparse worktrees avoided more than 20,000 files in three assignments. The combined cleanup did not show an immediate reduction in file event memory.
