---
id: T1491
title: Checks: a full run of the base in under 40 minutes
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T20:53Z
parent: T1342
---

## Goal

Every change to the base waits for a full run before it lands, several times a day. Two parts of it can be shorter without testing less.

After the image is built, the last test ends 25 minutes later, because nine test groups take 20 to 25 minutes each. On x86_64 about 8 minutes go into bringing the caches in before the build begins; on aarch64 it is 4.

The aim: a full run without a new desktop in under 40 minutes, where it takes 45 to 60 today.

## Done when

- [ ] No test group takes more than about 15 minutes, by more groups and not by fewer checks: the number of checks is the same before and after
- [ ] It is known why the caches take twice as long on x86_64, and what can be cut there is cut
- [ ] Three full runs after it, beside three before it

## Log

- 2026-12-24T19:12Z A third part, seen on 12-24 at 19:12Z: five runs build the same kernel at the same time. New kernel options (T905) landed at 18:15Z; that build takes 87 to 89 minutes, and a branch cannot use what another branch's run has built, nor can main.
  - So main and the four branches that had taken main over each build it again, and each run gets about an hour longer.
  - What to do from now on, at no cost: a change of the kernel lands alone, and no branch takes main over before main's image job has saved it.
  - To look at in this task: whether main can take over the kernel that the branch's green run built, without trusting anything that a stranger could have put there.
- 2026-12-24T20:49Z started
- 2026-12-24T20:49Z On base/checks-short, full run 51664624215 started.
  - Accounts in ten jobs, integrity in eleven groups, updates in seven parts; the same tests, four update results more are wanted (R1 to R4).
  - Longer than 15 minutes alone, left whole: Part P's power cuts (13 min of tests), the Flatpak tests (11), rouge-install I1 to I3 (10).
  - x86_64 caches: the import copied some 20 GB of objects (2 to 5 minutes); now hard-linked. The restore of the 5.8 GB freedesktop-sdk entry stays.
- 2026-12-24T20:53Z The change up to 123804c08 is read in full by the OS coordinator and accepted; what is left is the run's proof. It lands after T1305, whose new test part then gets its row in the table.
