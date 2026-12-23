---
id: T846
title: Files — Move a queued item only if it is still the one selected
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T14:07Z
blocked: Awaiting Apps review and actual Kit copy and move in generated folders on both Linux targets. Native Linux CI fails on unavailable identity and unsupported operations. Local non-CI runs may explicitly skip.
parent: T814
---

## Goal

Connect the Files transfer queue to Kit T834 for moves within one volume. Use the saved item and parent identities on every attempt. Keep the existing destination if a name is taken. Never turn a refused move into copy and delete.

A rename transfers no bytes. Refresh both affected folders and their cached descendants after a successful move. Keep the lifetime decision in T799 separate.

## Done when

- [x] Check conflict, Keep Both, cancellation, parents changing, a replaced source, raw names and crossing volumes. A completed move stays completed after a late Cancel. Do not silently undo a rename after a concurrent change.
- [ ] Review Kit’s remaining window between checking and renaming. Exercise the real operation on both Linux targets in generated folders before landing.

## Log

- 2026-12-23T13:58Z started: Sharing the original parent checks and selected item with the move operation on a separate branch. Reviewing Kit’s rename window and preserving successful outcomes across cancellations and refreshes.
- 2026-12-23T13:59Z Kit 27f080f0c calls identify_entries immediately before sys::rename. The rename refuses an existing target atomically. A changed source can still take that name between the two calls.
  - Checking the destination after success can identify a difference, but cannot prove when the replacement happened. Keep the result completed and refresh the listings even when the new item cannot be confirmed. No undo or fallback.
- 2026-12-23T14:00Z The shared copy and move producer typechecks against Kit 27f080f0c. A successful rename now carries confirmed, changed or unverified for the selected item at the new name. Any post-check failure, including a rejected call, keeps the rename completed and non-retryable. Cache invalidation uses the existing refreshEdit for both parents and descendants.
  - Preparing controlled tests and the separate generated native case.
- 2026-12-23T14:02Z 45 Mac checks passed. Three Linux-only cases were skipped. The controlled arm64 run in Linux-local memory started after 11 s in the shared lock. All 46 queue, meter and producer checks plus five move and cache checks passed.
  - Keep Both refused changed parents and a replaced source. The subsequent destination check gave confirmed, changed and unverified as expected, including a rejected promise. A changed destination still refreshed both parents and cached descendants with watches off.
  - Adding the same queued replacement check for a move waiting behind two copies. The real Kit copy and move tests remain separate.
- 2026-12-23T14:03Z checked: Check conflict, Keep Both, cancellation, parents changing, a replaced source, raw names and crossing volumes. A completed move stays completed after a late Cancel. Do not silently undo a rename after a concurrent change.
- 2026-12-23T14:03Z Signed local 0f664598c above the separate T814 test adjustment 221ad0c9f on kit/t846-files-move. Linux arm64 passed all 47 transfer checks and five move/cache checks on the final source, including a replaced selection queued behind two copies. These use controlled Kit calls and generated data.
  - The Mac typecheck and 46 checks passed against 27f080f0c, with three Linux-only cases skipped. Trial merges with T785/T819 at 6a20e117e, T834 at 27f080f0c and main 270740332 are clean. The merged Files and Trash typecheck passed with 56 checks and five skips.
  - Kit still compares before moving by name. A swap between the two can move the wrong file. Checking the destination on its original handle cannot tell which change came first, and a later change is still possible. Files never rolls back or retries a committed move. No UI, fallback, push or native build.
- 2026-12-23T14:03Z blocked: Awaiting Apps review and actual Kit copy and move in generated folders on both Linux targets. Native Linux CI fails on unavailable identity and unsupported operations. Local non-CI runs may explicitly skip.
- 2026-12-23T14:05Z Reviewed 0f664598c. All 52 controlled Linux cases passed, and the branch merges cleanly with 5f027db1a. Asked Kit to take it with T800 and T834 once the item check compiles.
  - Checking a name and renaming it remain two calls. The destination check cannot establish when a change happened. Keep the command out of live use pending review of that limitation.
- 2026-12-23T14:07Z Kit reviewed the remaining interval. Rename operates on a name. Staging under a hidden name could strand the original on a crash and was rejected. Keep the exclusive rename and tell the person where Files checked if the item now differs or cannot be verified. Never automatically reverse it or retry. Native checks remain open.
