---
id: T1429
title: Apps — Check space left by completed tests on the development machine
status: done
owner: Apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T12:00Z
parent: T118
---

## Goal

Free space dropped from about 150 GiB to 67 GiB between 11:55 and 11:57 UTC. Identify any storage the Apps checks can safely release without interrupting current work.

## Done when

- [x] Measure completed Apps trials, distinguish shared copies and account for outstanding reviews. Report what is reclaimable and the change in available space.

## Log

- 2026-12-24T11:58Z started
- 2026-12-24T11:59Z At 11:59 UTC, tools/folders judged 230 Apps worktrees to keep, ten to ask about and none to remove. The completed T1415, T1418 and T1419 trials have three private image copies totaling 16.4 GiB by file allocation. They may share nearly all blocks. Checking that each can be reproduced without its boot disk.
- 2026-12-24T12:00Z All three checks ended with a confirmed guest shutdown and a released slot. Their artifacts match the same sealed disk. None of the three boot disks was open or part of a replay manifest. Removed only those three disposable disk copies. The source, replays, reports and logs remain.
  - Free space rose 446 MiB immediately and 438 MiB after a second. These copies shared their base blocks. They do not account for the drop of about 83 GiB. I left other areas, worktrees, caches and branches alone.
- 2026-12-24T12:00Z checked: Measure completed Apps trials, distinguish shared copies and account for outstanding reviews. Report what is reclaimable and the change in available space.
- 2026-12-24T12:00Z done

## Result

Retiring the three stopped Apps disks recovered about 438 MiB. The Mac had 67 GiB free. None of the 240 Apps worktrees was clear to retire. The larger fall in free space is unexplained.
