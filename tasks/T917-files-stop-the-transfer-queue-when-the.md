---
id: T917
title: Files — Stop the transfer queue when the session actually ends
status: in-progress
owner: Files transfer agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:08Z
blocked: Verified that the reviewed patch is in Kit run 51389935984 on kit/joint-j4 at 6aef276f4. Waiting for both Linux targets by 18:07 UTC.
parent: T856
---

## Goal

In the T856 trial the Files process closed the cache while its queue could still issue work. End admissions and stop the outstanding jobs from the actual Files shutdown handler. Closing the last browser must keep work alive. Preserve a result that committed before cancellation won.

Use generated requests. Leave the visual handoff and the Quit question with T856. Do not replay work at the next start.

## Done when

- [x] Show that closing a browser preserves transfers. End the session with queued and running work, a pending admission and a conflict. Cancel each at most once and preserve a late success. Check repeated shutdown and the current shutdown order.
- [ ] Review the change and land only after both Linux results. Leave the real desktop sign-out check with T859.

## Log

- 2026-12-23T16:38Z started
- 2026-12-23T16:39Z The real startFiles finish handler marks the session finished, cancels pending visits, disposes dialogs, closes the cache and persists the last window. Dialog disposal can notify listeners synchronously. Testing that admissions close before any of those callbacks, while an explicit browser close keeps the queue alive.
- 2026-12-23T16:39Z The regression failed on 2b074cd70. During actual session teardown a generated dialog listener received a fifth transfer ID, and neither running producer saw an abort before cache closure. Moving queue end immediately after the finished flag closes that gap.
- 2026-12-23T16:40Z The new test passed with the real startFiles callbacks and the session queue, a controlled producer and generated data. Closing the last browser kept work alive. Ending twice aborted each running job once before disposal, retired the waiting job and conflict, refused both delayed and synchronous admissions and preserved a late 40-byte success.
  - The six focused suites passed 111 tests with 17 platform or helper skips. Strict Files type checking and the diff check passed. Sent the two-file patch for review. No native window, session sign-out or hosted check.
- 2026-12-23T16:40Z checked: Show that closing a browser preserves transfers. End the session with queued and running work, a pending admission and a conflict. Cancel each at most once and preserve a late success. Check repeated shutdown and the current shutdown order.
- 2026-12-23T16:40Z Checked the order in an isolated copy. Ending transfers only just before cache closure still let the dialog callback enqueue a fifth job. The test caught it. The reviewed patch ends admission before disposing any dialog.
- 2026-12-23T16:41Z blocked: Awaiting Apps review before local signature. Both Linux results are still required before landing.
- 2026-12-23T16:42Z Approved and signed local 9559b3df2 on kit/t917-files-end from 2b074cd70. The committed diff matched the two reviewed files exactly and the worktree is clean. No push or hosted job.
- 2026-12-23T16:42Z blocked: Awaiting shared Kit checks on both Linux targets for 9559b3df2 before landing. Desktop sign-out remains with T859.
- 2026-12-23T16:42Z Reviewed the actual session finish order and the two failing variants. Verified the signed two-file commit 9559b3df2 and sent it to Kit for the next shared Linux checks. The focused run passed 111 tests with 17 platform skips.
- 2026-12-23T17:08Z blocked: Verified that the reviewed patch is in Kit run 51389935984 on kit/joint-j4 at 6aef276f4. Waiting for both Linux targets by 18:07 UTC.
