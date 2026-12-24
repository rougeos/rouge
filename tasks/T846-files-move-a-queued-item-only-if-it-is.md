---
id: T846
title: Files — Move a queued item only if it is still the one selected
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:23Z
parent: T814
---

## Goal

Connect the Files transfer queue to Kit T834 for moves within one volume. Use the saved item and parent identities on every attempt. Keep the existing destination if a name is taken. Never turn a refused move into copy and delete.

A rename transfers no bytes. Refresh both affected folders and their cached descendants after a successful move. Keep the lifetime decision in T799 separate.

## Done when

- [x] Check conflict, Keep Both, cancellation, parents changing, a replaced source, raw names and crossing volumes. A completed move stays completed after a late Cancel. Do not silently undo a rename after a concurrent change.
- [x] Review Kit’s remaining window between checking and renaming. Exercise the real operation on both Linux targets in generated folders before landing.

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
- 2026-12-23T15:05Z Reviewed 0f664598c in a870cf48c. Other-volume refusals never turn into copy and delete. The destination check preserves a committed move after Cancel, including changed or unverified results.
  - Kit still checks the item and renames by name in separate calls. A later identity check cannot establish which change came first. Keep the affected destination visible and do not offer automatic retry or reversal.
- 2026-12-23T15:06Z Starting the T814 follow-up at b2ad3c10f. Hold both folder refreshes open after a copy and a move commit, then check what happens to a third queued transfer and late Cancel. Use controlled Kit replies and generated files only.
- 2026-12-23T15:07Z Reproduced on b2ad3c10f with the Kit wrappers at a870cf48c and generated files. After a successful copy and move both cache refreshes started. With both reads held open, the third request and the first two results timed out after 6.1 seconds. Late Cancel could not release the slots.
- 2026-12-23T15:09Z The producer now queues cache invalidation separately. The copy and move completed with both reads still pending, the third request ran and rejecting the reads changed neither result. Late Cancel and Retry left both successes intact. The Mac passed 47 transfer checks and the Files typecheck. Twelve Linux cases skipped. Checking the cache and its descendants on local Linux with generated data.
- 2026-12-23T15:09Z Signed 6cf86df4b locally on kit/t846-files-settle above b2ad3c10f. With the Kit TypeScript sources at a870cf48c the local arm64 Linux run passed 57 controlled transfer checks and six cache and move checks under the shared lock.
  - Held both listings during a committed move with watches disabled. New readers could not see either old listing. Both parents and cached descendants refreshed after release. The working tree and whitespace checks are clean.
  - Generated files and controlled replies only. The native Linux pair, T834 rename limitation and T800 named partial file work remain separate. No build, workflow or push.
- 2026-12-23T15:10Z Reviewed 6cf86df4b and the controlled before and after checks. The third item starts while both refreshes are pending. New readers see no stale folder. The native results are still required. Sent the signed change to Kit for a joint check with c2f135484.
- 2026-12-23T15:10Z blocked: Waiting for repaired T800 and T834, then a joint check including 6cf86df4b. No live transfer before both Linux targets pass.
- 2026-12-23T15:25Z The joint check request now uses 19cdaedfa from T856. This includes the slot release in 6cf86df4b and checks that a late identity read cannot add a stopped transfer.
- 2026-12-23T15:26Z blocked: Waiting for Kit T800, T834 and the joint run with 19cdaedfa, which includes 6cf86df4b.
- 2026-12-23T15:34Z blocked: Kit shared run 51369992705 at 5dfa68d00 started at 15:32 UTC. Check the app results for both Linux architectures by 16:39 UTC.
- 2026-12-23T16:01Z blocked: Awaiting Kit 51375569159 at 1fb2b3752 on both Linux targets. Check by 17:06 UTC. The previous run passed the app suites on arm64 but failed in Kit Quick Look before the x86_64 checks.
- 2026-12-23T16:30Z blocked: Kit 51375569159 passed the Apps suites on arm64. A Quick Look failure in Kit prevented x86_64. Waiting for both targets in 51380399829 at 2b074cd70 with the T102 fix. Check by 17:28 UTC.
- 2026-12-23T16:54Z blocked: On main in db7765b85. Verified the Apps sources match 2b074cd70 in run 51380399829. The arm64 app suites passed. Waiting for the x86_64 result by 17:28 UTC before closing this check.
- 2026-12-23T17:23Z unblocked: Checked the two unit logs from 51380399829 at 2b074cd70 against the Apps files on main.
  - The five app suites passed 326 checks per Linux target. Two checks for a missing decoder skipped because it was present.
  - The x86_64 job failed in the separate Kit app-name monitor. Kit confirmed the five-second delay is tracked in T937.
- 2026-12-23T17:23Z checked: Review Kit’s remaining window between checking and renaming. Exercise the real operation on both Linux targets in generated folders before landing.
- 2026-12-23T17:23Z done

## Result

At db7765b85 native moves on both targets refused a replaced selection and kept the existing target.

Another writer can still change a name between checking and renaming. Files checks the result and never tries to undo it automatically.
