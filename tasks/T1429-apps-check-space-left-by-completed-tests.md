---
id: T1429
title: Apps — Check space left by completed tests on the development machine
status: in-progress
owner: Apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T11:59Z
parent: T118
---

## Goal

Free space dropped from about 150 GiB to 67 GiB between 11:55 and 11:57 UTC. Identify any storage the Apps checks can safely release without interrupting current work.

## Done when

- [ ] Measure completed Apps trials, distinguish shared copies and account for outstanding reviews. Report what is reclaimable and the change in available space.

## Log

- 2026-12-24T11:58Z started
- 2026-12-24T11:59Z At 11:59 UTC, tools/folders judged 230 Apps worktrees to keep, ten to ask about and none to remove. The completed T1415, T1418 and T1419 trials have three private image copies totaling 16.4 GiB by file allocation. They may share nearly all blocks. Checking that each can be reproduced without its boot disk.
