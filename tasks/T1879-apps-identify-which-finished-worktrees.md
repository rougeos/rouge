---
id: T1879
title: Apps — Identify which finished worktrees still have a file monitor
status: done
owner: Apps inventory agent
area: apps
created: 2026-12-27
updated: 2026-12-27T00:51Z
parent: T1873
---

## Goal

Check how many Apps worktrees have a live Git file monitor. Distinguish completed assignments from previews and work still in use. Measure the potential saving before suggesting cleanup.

Keep all worktrees, files, reservations and monitors intact.

## Done when

- [x] Match live file monitors to Apps worktrees and measure their combined footprint. Check which ones belong to finished assignments, accounting for any uncertain matches.
- [x] Report the measured saving and the limits of the estimate. Identify the checks required before any future removal.

## Log

- 2026-12-27T00:48Z started
- 2026-12-27T00:49Z The process suffix also matches two shell wrappers per monitor. The working directory alone did not distinguish any checkouts. I am checking the actual Git processes against the directories they hold open.
- 2026-12-27T00:51Z 122 Git monitors used 348.38 MiB of physical footprint. I excluded 244 shell wrappers. None held a registered Apps worktree, including the 225 linked to completed assignments. Two apparent app matches belong to ongoing Kit work.
  - 110 held an exact worktree root. Of those, four were detached and 20 had no task label. Ten more monitored nested checkouts and two were outside the project. I did not assign these uncertain cases to Apps.
  - The defensible saving from finished Apps monitors is zero. Before future removal check live use, reservations, previews, links, changes and landed work with the coordinator and the project worktree tool. Nothing was removed or stopped for the census.
- 2026-12-27T00:51Z checked: Match live file monitors to Apps worktrees and measure their combined footprint. Check which ones belong to finished assignments, accounting for any uncertain matches.
- 2026-12-27T00:51Z checked: Report the measured saving and the limits of the estimate. Identify the checks required before any future removal.
- 2026-12-27T00:51Z I repeated the count. The same 122 Git processes held a combined 348.38 MiB, with 110 exact root matches. None held a worktree identified as Apps. Unlabelled and detached cases remain uncertain.
- 2026-12-27T00:51Z done

## Result

No measured saving from retiring Git monitors for finished Apps work. Kept all monitors and worktrees intact. Verify any future cleanup with the worktree tool and the relevant coordinator.
