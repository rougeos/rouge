---
id: T917
title: Files — Stop the transfer queue when the session actually ends
status: done
owner: Files transfer agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:50Z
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
- 2026-12-23T17:10Z blocked: Kit 51389935984 at 6aef276f4 stopped before Apps tests. The arm64 renderer build was missing material_filled. Notified Kit and requested new checks on both Linux targets.
- 2026-12-23T17:16Z blocked: Kit corrected both renderer initializers and started 51391698860 on c52558028. Confirmed no Apps files changed. Check both Linux results by 18:21 UTC.
- 2026-12-23T17:44Z blocked: Run 51391698860 on c52558028 passed Apps on arm64. Kit’s first-size check could not find the compositor. x86_64 was skipped. Kit has the failure and the request for the next run.
- 2026-12-23T17:44Z The Files session teardown case passed on arm64. The test ends admission when the session ends and keeps transfers alive across a window close.
- 2026-12-23T17:45Z blocked: J5 51395703930 on e9e1406d4 moves the first-size check to the shard with a compositor. No Apps files changed. Waiting for both Linux targets by 18:40 UTC.
- 2026-12-23T17:47Z blocked: Corrected scope from Kit. J5 51395703930 checks arm64 and macOS. Confirmed the same patch in K2 51398035679 at d6579deaa for x86_64. Checking both by 18:52 UTC.
- 2026-12-23T18:04Z Verified 0c98a5a75 on main matches the reviewed session shutdown change. Kit T858’s application API is also present. T856 covers the window handoff.
- 2026-12-23T18:04Z blocked: Landed in 171946f81. Checking arm64 run 51395703930 and x86_64 run 51398035679 before closure, by 18:52 UTC.
- 2026-12-23T18:14Z Read arm64 job 158816070024 in run 51398035679 on d6579deaa. Ending a session closed transfer admission before teardown. A browser close left it open.
  - Store passed 18 tests and Files passed 327. The check for a missing image helper skipped because the helper was present. The x86_64 result is outstanding.
- 2026-12-23T18:32Z J5 run 51395703930 at e9e1406d4 did run both Linux targets. Read jobs 158804605974 and 158824952367. Each passed 282 Files and 12 Store checks. The Files missing-helper case skipped with its helper installed.
  - The run failed. Four x86_64 system helper checks failed in the area of T937. Two macOS Kit picture cases timed out. Told Kit and kept K2 verification separate.
- 2026-12-23T18:50Z Read x86_64 job 158838993452 and arm64 job 158816070024 from 51398035679. Each passed 386 Apps checks with two missing-helper cases skipped. Five separate Kit system checks failed on x86_64 and are tracked in T937.
  - The entire apps tree matches main. Kit landed the changes before we received both results. Asked Kit to preserve the order in future joint runs.
- 2026-12-23T18:50Z done

## Result

Files stops admitting work on session shutdown and keeps running after a browser closes. Landed at 0c98a5a75. The installed sign-out check remains in T859.

Both Linux app suites passed. The timing item remains unchecked because verification finished after landing.
