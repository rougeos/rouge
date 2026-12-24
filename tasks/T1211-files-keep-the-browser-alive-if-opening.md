---
id: T1211
title: Files — Keep the browser alive if opening another folder cannot save the visit
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:06Z
parent: T856
---

## Goal

T1209 reproduced an Open request ending the Files session. While a browser is already open, Files checks a new folder and commits the visit through the mounted screen. If saving the visit fails, keep the browser, pending dialog and transfer alive.

Handle that failure in the existing launch path. Keep ordinary local navigation and the later choice of window in T820 separate. Do not retry a visit automatically.

## Done when

- [x] Prove the failure with the real visit callback, SQLite and a second writer. Include a transfer and a Save draft. Check the current path, selection, search and history as well as the saved row.
- [x] Release the failed request and let a later valid request work. Check a queued request, explicit close, shutdown and a stale callback. Keep paths out of diagnostics and avoid changes to the design.
- [x] Review the change with the current Kit and verify both Linux targets before landing.

## Log

- 2026-12-24T03:55Z started
- 2026-12-24T03:55Z The startup and launch fixture hashes on b6afbbad6 match the T1209 reproduction. Replaying with the actual visit callback, live SQLite connection and a queued transfer before changing startup.
- 2026-12-24T03:56Z Both new tests failed on b6afbbad6 before the fix. A second writer produced SQLITE_BUSY (5) at FilesWindows.persist in the mounted visit callback with both ordinary and synchronous commits. The failed visit had another Open queued, a Save draft and an active transfer.
- 2026-12-24T03:57Z The pending path is now assigned before rendering. In an isolated comparison with only that line moved back, the synchronous render failed. The callback had already released its pin before show returned, producing an extra window-open error.
  - Both render modes now keep the Home row, selected item, search, history and Save draft. One controlled transfer finishes. The failed visit releases only its own pin, the next queued folder opens and the old callback stays inert during the new request, after close and after shutdown.
- 2026-12-24T03:57Z Mac launch suite passed 54 checks with 10 Linux checks skipped. Files types, startup structure and whitespace checks passed. Replay with bash build/t1211/check all. Sent the two-file patch for independent review and Linux verification.
- 2026-12-24T03:57Z checked: Prove the failure with the real visit callback, SQLite and a second writer. Include a transfer and a Save draft. Check the current path, selection, search and history as well as the saved row.
- 2026-12-24T03:57Z checked: Release the failed request and let a later valid request work. Check a queued request, explicit close, shutdown and a stale callback. Keep paths out of diagnostics and avoid changes to the design.
- 2026-12-24T03:57Z blocked: Awaiting Apps review with the current Kit and verification on both Linux targets.
- 2026-12-24T04:00Z Coordinator started a combined Linux arm64 Files run on the two fixes for a failed folder visit and for a missing destination that already came back.
- 2026-12-24T04:01Z Independently replayed all 15 T1209 cases with the candidate. With a second writer holding the database, the original Home stayed open, the saved row stayed intact and the pending Save confirmed its draft name. The original code closed the database and failed Save.
- 2026-12-24T04:02Z Signed 0d3b75f42 on kit/t1211-visit after matching the reviewed patch. Both synchronous and deferred rendering have regressions. The combined Linux check is queued behind other guest work.
- 2026-12-24T04:03Z The combined check has waited three minutes for a local Linux slot. The Mac launch tests and the separate 15-case replay finished while it waited.
- 2026-12-24T04:04Z The combined Linux arm64 run passed both new cases, all three Close checks, types, structure and 524 Files checks in all. Only the absent-helper case skipped. The shared branch at 9b1e0d475 matches the reviewed Apps tree.
- 2026-12-24T04:05Z blocked: Waiting for the shared Linux arm64 and x86_64 results and landing. The local replay and combined local run passed.
- 2026-12-24T04:11Z In shared Kit run 51506102329 at 02425fd8d. Applied the 17 Apps changes to main separately and matched the complete Apps source tree. Arm64 was still running at 04:08 UTC. The x86_64 jobs follow it. T1212 tracks the joint follow-up.
- 2026-12-24T05:06Z unblocked
- 2026-12-24T05:06Z Landed as ee97f14cd on main. Compared all of apps and kit at 3687a4105 with the tested 02425fd8d8. Both match. Read the arm64 and x86_64 results of 51506102329. Each passed 630 app tests and 65 Files window checks. Two tests for an absent decoder skipped on each.
- 2026-12-24T05:06Z checked: Review the change with the current Kit and verify both Linux targets before landing.
- 2026-12-24T05:06Z done

## Result

If saving a requested visit fails, Files releases that request and keeps the existing browser, selection, history, search and Save draft. The next valid request can still open. Both immediate and deferred rendering passed.
