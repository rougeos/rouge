---
id: T1637
title: Files — Commit transfer requests before starting the engine
status: done
owner: Files transfer agent
area: apps
created: 2026-12-26
updated: 2026-12-26T13:59Z
parent: T881
---

## Goal

D529 makes SQLite the source of transfer requests. Integrate the current selection checks and queue with one committed request per group, then claim each item once before running the producer.

Start with regular files and the existing operation boundaries. Keep earlier sessions’ uncertain outcomes available by source and destination. Preserve the checks for Move. Do not add a second copy mechanism or a new window.

## Done when

- [x] Use the existing Files database and a compatible migration. Exercise the real admission boundary. A failed request write cannot start work, and only a successful claim can dispatch an item.
- [x] Interrupt after publication and before the outcome write. Reopen, show both locations in the recovery reading and observe no retry, overwrite or deletion. Check multiple readers and cancellation without regressing ordinary copy and move.
- [x] Review the exact staged change and run the applicable Linux checks on both architectures before landing.

## Log

- 2026-12-26T12:23Z started: Tracing the approved selection and queue boundary on e9c5898f6 and preparing an isolated Files worktree.
- 2026-12-26T12:29Z The isolated Files session now submits validated groups in one LiveDb transaction. A one-use query releases the original item proofs to the engine only after commit, so a nested savepoint alone cannot start work. The first Mac pass completed strict types and 141 existing checks with 18 platform skips. Next are rollback, claim and interruption controls.
- 2026-12-26T12:32Z A controlled child exited after an exclusive fixture appeared and before the result write. Reopening recovered the two locations and a claim with no result. No producer ran again. SQLite controls also covered a refused second insert, silent outer rollback, two readers, Keep Both, cancellation and a lost Move result write. The real Kit copy variant needs Linux directory pins.
- 2026-12-26T12:36Z checked: Use the existing Files database and a compatible migration. Exercise the real admission boundary. A failed request write cannot start work, and only a successful claim can dispatch an item.
- 2026-12-26T12:36Z Signed local candidate 27774b66c on kit/t1637-transfer-request from e9c5898f6. The v5 migration preserves v4 windows. A rollback releases the group and leaves no Quit guard. Missing, rolled-back and uncertain claims never dispatched. Confirmed results are deleted on dismissal.
  - Mac strict types passed. Across eight targeted Files suites 262 checks passed, 61 skipped and none failed. A private test process published the controlled fixture and exited before recording its outcome. The reopened claim retained both keys without a second dispatch. The Linux Kit copy, both architectures and coordinator review remain open. No screen changes.
- 2026-12-26T12:43Z Verified the signed 27774b66c patch. Hosted trial 51948810097 on arm64 passed all 149 checks with no skips, including Kit Copy across a real process exit. Preparation took 38 seconds and checks 5 seconds. Linux x86_64 and full integration are still outstanding.
- 2026-12-26T12:56Z Compared the staged Files and Store trees with 27774b66c and d2f2349e0. They match. Hosted arm64 trial 51950757901 on 63f088773 includes Clippy, types, Rust and app tests, Files opening and the two-window case. Review by 13:15 UTC. Both Linux suites still need to run.
- 2026-12-26T13:05Z Hosted arm64 51950757901 at 63f088773 passed after 46 s of preparation and 463 s of checks. The 669 Files passes include a real copy interrupted after publication. All 65 Files window cases and answering.two passed. Three first frames drew 22 correct rows.
  - Added the reviewed T1648 watch change on the same branch at ab7de7994. Hosted x86_64 trial 51951814328 is running with the matching framework. Check by 13:26 UTC.
- 2026-12-26T13:15Z The hosted x86_64 check 51951814328 passed on ab7de7994 after 55 s of preparation and 460 s of checks. The 670 Files passes include Kit Copy across a process exit. All 65 Files window checks and answering.two passed. Three first frames each showed 22 correct rows.
  - Full Kit run 51952901489 started on the same commit for arm64 and x86_64. Check by 13:55 UTC.
- 2026-12-26T13:35Z checked: Interrupt after publication and before the outcome write. Reopen, show both locations in the recovery reading and observe no retry, overwrite or deletion. Check multiple readers and cancellation without regressing ordinary copy and move.
- 2026-12-26T13:35Z Full run 51952901489 on ab7de7994 passed the arm64 unit and Files window jobs. All 670 Files tests and 65 window cases passed, including the interrupted copy and two active windows. The three first draws each showed 22 matching rows. Waiting for the remaining jobs and x86_64.
- 2026-12-26T13:55Z The x86_64 unit job passed the same 901 Apps tests including the interruption, with two expected helper skips. Five x86_64 behaviour jobs were still running at the 40 minute check, after 26 minutes of preparation and build. Asked Kit once and left them running while reviewing the List alignment and window restoration.
- 2026-12-26T13:59Z checked: Review the exact staged change and run the applicable Linux checks on both architectures before landing.
- 2026-12-26T13:59Z Reviewed the staged tree against ab7de7994. Apps matched exactly. Full Kit run 51952901489 passed. Each architecture passed 670 Files tests and 65 Files window checks, including three 22-row first draws and the two-window case. Two helper cases across Apps were skipped as expected.
  - Landed at c2ec25a2f on main. The installed recovery notice is separate in T881.
- 2026-12-26T13:59Z done

## Result

Files records each transfer before dispatch. After an interruption an uncertain result keeps both locations and is never retried automatically. Verified on arm64 and x86_64, landed in c2ec25a2f.
