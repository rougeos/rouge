---
id: T1362
title: Files — Reserve one source name while a move is in progress
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:37Z
parent: T1356
---

## Goal

Apply the T1356 comparison to the browser commands. Exclude a second Move, Trash or Rename consuming the same parent and exact name for the duration of the native operation only.

Keep separate hard links, copies and unrelated moves working. Release even on failure or after the browser closes. Leave external changes to Kit identity checks and destination verification.

## Done when

- [x] Exercise competing browser commands in both orders. Verify exact names, unrelated operations, queue retry and cancellation, release on failure and closure. Review the reachable callers of each destructive operation.
- [x] Reproduce the T1353 overlap on the updated Files tree, check the two Linux targets and compare the resulting files on main.

## Log

- 2026-12-24T09:26Z started
- 2026-12-24T09:26Z Reviewed all current callers. Browser Move uses the bound transfer producer, Trash uses moveToTrash and Rename uses prepareRename at confirmation. The older direct move method has only low-level tests and lacks original item proof. Leaving it out of browser commands and retaining that coverage.
- 2026-12-24T09:28Z The original tree passed T1355’s 19-case replay, including both replacement cases. Three new tests failed there as expected. The second call entered Rename, Trash or a queued Move while the first still owned its source.
  - The candidate gives every browser and the transfer producer the same required guard. Only the active call holds a reservation, which is released before any refresh or destination check.
- 2026-12-24T09:30Z All six orderings of browser Move, Trash and Rename refused a second operation on the same source before it reached Kit. The 15 mounted cases also covered unrelated work, hard links, closure, failure, fresh retries and an outside replacement. T1355 reported the external change and withheld Undo.
  - The Files type check passed. Five suites passed 163 tests with 61 skipped locally and no failures. The replay and four-file review patch are in build/t1362. Native Linux and main checks remain with the coordinator.
- 2026-12-24T09:30Z checked: Exercise competing browser commands in both orders. Verify exact names, unrelated operations, queue retry and cancellation, release on failure and closure. Review the reachable callers of each destructive operation.
- 2026-12-24T09:34Z Reviewed the four files. With T1355 and T1361 on be8139882, all 15 mounted cases passed. Linux arm64 passed 312 checks without skips, plus types and structure.
  - On Btrfs I held a Trash call through the private mount. Both Rename and Move from Home refused the busy entry. A copy and a move of the other hard link completed. After releasing Trash, Undo and a later Rename succeeded. I checked file contents and inode relationships.
  - Signed as bd5938625. Reapplying all three signed changes in order reproduced the tested Files tree 30aeb7a12.
- 2026-12-24T09:34Z blocked: Awaiting the Kit build after joint-j0. Both hosted targets and main comparison remain.
- 2026-12-24T11:32Z Matched the reviewed changes to 37b4f14f7 in T1373. The Apps code was unchanged through 1bd7fb761. Both targets passed 808 app tests and the same 65 Files window checks in run 51562471688.
- 2026-12-24T11:32Z blocked: Both Linux checks passed. Waiting for the Kit landing in T1373 and comparison with main.
- 2026-12-24T12:21Z blocked: T1388 passed both Linux targets. The same app changes passed arm64 on the current framework. Awaiting x86_64 and comparison on main in T1426.
- 2026-12-24T12:37Z unblocked
- 2026-12-24T12:37Z Verified 37b4f14f7 in the combined change 9c03aea91. Run 51579990825 passed on both Linux targets. I checked the cases and compared the entire Apps tree on main at 6f1f9640f with that build. T1426 records the jobs.
- 2026-12-24T12:37Z checked: Reproduce the T1353 overlap on the updated Files tree, check the two Linux targets and compare the resulting files on main.
- 2026-12-24T12:37Z done

## Result

A pending move now reserves its source name across windows. Other items can still move, and a canceled request frees its place. Landed in 6f1f9640f.
