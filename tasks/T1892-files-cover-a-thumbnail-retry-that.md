---
id: T1892
title: Files — Cover a thumbnail retry that outlives its reader
status: done
owner: Files retry test agent
area: apps
created: 2026-12-27
updated: 2026-12-27T03:34Z
parent: T1884
---

## Goal

Add a deterministic regression for the retained work observed in T1884. Delay one folder refresh, remove many thumbnail requests, leave another reader in place and verify when each answer settles. Use the Files test harness and real cache logic without timing garbage collection.

The implementation is separate. Keep this change to tests only.

## Done when

- [x] Show that the current test fails on the parent while the actual refresh is still held. Confirm departing readers settle without another decode, the remaining row keeps its retry and a replaced file never receives old pixels.
- [x] Hand the coordinator a focused test diff and command. Compare the combined change with the original failure before sending to Kit.

## Log

- 2026-12-27T01:21Z started
- 2026-12-27T01:22Z The queue tests already cover a late signal and a retired row, but they supply a hand-made promise. I will delay the actual cache refresh after it reads the directory. This lets the test check cancellation before releasing the refresh, then check the surviving row.
- 2026-12-27T01:23Z On 3eb8eb596 the focused case got zero answers by the next event-loop turn after 24 aborts while readdir remained held. The same-name replacement control passed. It requires false for a retry offered before the replacement notice. The gate is released in finally.
- 2026-12-27T01:24Z Adding one assertion to the existing queue test exposed the second failure on the parent. A new listing started the surviving retry without aborting the old wait. Each half of the T1891 change alone left the other failure. With both changes the three focused cases passed. Preview, thumbnail queue and visible picture tests passed 53 checks, skipping two Linux byte-name cases on the Mac.
- 2026-12-27T01:24Z checked: Show that the current test fails on the parent while the actual refresh is still held. Confirm departing readers settle without another decode, the remaining row keeps its retry and a replaced file never receives old pixels.
- 2026-12-27T01:25Z The private test.patch and README are in build/t1892. Run bash build/t1892/replay red on the parent and use green or suite with the T1891 patch. The tests observe signal and retry behavior directly. They do not measure retained memory or require garbage collection.
- 2026-12-27T01:25Z checked: Hand the coordinator a focused test diff and command. Compare the combined change with the original failure before sending to Kit.
- 2026-12-27T01:25Z I repeated the new checks on the parent of 8c9a5d3af. Neither the 24 cancelled requests nor the old signal during rename retired in time. Both checks passed with the change. The same-name replacement rejected the old row. Sent the tests to Kit in the signed commit with T1891.
- 2026-12-27T01:25Z blocked: Waiting for the two integrated Linux checks and landing with T1891.
- 2026-12-27T02:48Z Kit included 11302f0b1 in 1ec1f6959 for combined run 36. Framework run 52045782160 and desktop run 52045794668 cover that revision.
- 2026-12-27T03:19Z In combined run 36, Kit 52045782160 passed on arm64 and x86_64, including unit, picture and all six behaviour jobs on each. The source tree at a453c12090 is identical to 1ec1f6959.
  - After 37 minutes, desktop 52045794668 still reported three of four arm64 parts. Asked Kit once for its status.
- 2026-12-27T03:19Z blocked: Waiting for Kit to land the combined changes, then a comparison of the Files changes on main.
- 2026-12-27T03:20Z Kit confirmed that the desktop run is making progress. The fourth arm64 part is repeating a check of window movement at the edge of the screen. Kit will compare the result before landing.
- 2026-12-27T03:34Z unblocked: The change landed in 8af2c730f.
- 2026-12-27T03:34Z Verified combined run 36 at a453c12090. The Files directory on main at 2446c6049 matches exactly (26a792674). Desktop 52045794668 passed all four parts on both architectures.
  - I read the Files results in both unit logs from 52045782160. Each passed 726 of 727 with zero failures. Only the case for a missing helper was skipped. The held thumbnail retry and all eight saved selection cases ran on each target.
- 2026-12-27T03:34Z done

## Result

The regression checks cover cancellation while the folder read is held and replacement of a pending retry. The tests pass with T1891 on both Linux targets.
Landed in 8af2c730f.
