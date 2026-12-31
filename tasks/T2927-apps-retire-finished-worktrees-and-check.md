---
id: T2927
title: Apps — Retire finished worktrees and check outstanding installed tests
status: done
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2026-12-31T10:32Z
parent: T118
---

## Goal

The lead coordinator reports 54 GiB free. Check which Apps tasks have landed and satisfied their installed checks. Preserve open previews, work in progress and branches with unmerged changes.

## Done when

- [x] Compare Apps tasks with their landing and verification evidence. Close only fully completed work.
- [x] Run the folder tool, remove eligible finished Apps worktrees and report the remaining limits to the lead coordinator.

## Log

- 2026-12-31T10:21Z started
- 2026-12-31T10:24Z I counted 169 worktrees with the Apps prefix. Of the 73 earlier open Apps tasks, T1105, T1120 and T1153 had every box checked. The screen reader on the installed system and the combined Files and Preview landing remain outstanding. T2646 has no checklist and needs a read-only handoff from Files.
  - The PC picture from image 35 completed the installed comparison for T1126. I checked the main landing before closing it. The folder tool spent over two minutes classifying this checkout.
- 2026-12-31T10:28Z The tool read 685 worktrees in about 160 seconds. The 169 with the Apps prefix and six more associated with Apps tasks returned 143 keep and 32 ask before closing T1126.
  - Seven finished checkouts descend entirely from main. Two further checkouts have every changed file in main’s history. I preserved the local evidence and used the folder tool to check those nine again for removal. No active preview is among them.
- 2026-12-31T10:28Z checked: Compare Apps tasks with their landing and verification evidence. Close only fully completed work.
- 2026-12-31T10:32Z The tool removed nine finished worktrees in five minutes. I checked that all nine paths were gone, the seven branches still had the same tips, and the 27 local items saved from ignored folders were present. Two checkouts had no branch. No active preview was touched.
  - Of the original 32 marked ask, eight were removed after saving local items. The others had edits, dependencies or content I could not match on main. The ninth removal followed T1126 closing. The Apps prefix count is now 161 including a new checkout for the Library fix.
  - The disk had 121 GiB available during the concurrent cleanups. This is a reading for the whole machine. I reported the results to the lead coordinator.
- 2026-12-31T10:32Z checked: Run the folder tool, remove eligible finished Apps worktrees and report the remaining limits to the lead coordinator.
- 2026-12-31T10:32Z done

## Result

Closed the Files icon check from the installed image. Removed nine finished worktrees and kept the branches, local evidence and every active preview. Open installed checks stay on the board.
