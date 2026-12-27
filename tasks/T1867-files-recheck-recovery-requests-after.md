---
id: T1867
title: Files — Recheck recovery requests after the transfer record commits
status: done
owner: Files transfer agent
area: apps
created: 2026-12-27
updated: 2026-12-27T00:29Z
parent: T1155
---

## Goal

T1862 found that Retry and Keep Both can start a new lookup with the old proof. It did not include the saved queue. Trace the Files part of this problem through the existing durable handoff. A late action on a conflict or failed job must not open a replacement installation from an obsolete confirmation.

Keep this trial private and independent of Kit T1865. Use generated data and a recording producer. No real file operations, UI, service or schema changes.

## Done when

- [x] Check what Files can still stop before dispatch if the installation changes during submission, waiting, claim and restart. Include old callbacks from another window, an unrelated request and a restored session. Do not assume an earlier waiting row is still waiting.
- [x] Identify the smallest place to bind confirmation to the attempt. Show a failing control and a private comparison preserving live results, Stop and ordinary copy behavior. Separate this from the native open ordering that belongs to Kit T1865.

## Log

- 2026-12-27T00:22Z started
- 2026-12-27T00:23Z TransferRequests saves the group inside its caller’s transaction. Only a committed live read admits the jobs, and the scheduler can enter claim before enqueue returns. Publishing the claim notifies readers synchronously before the producer runs. I will inject installation changes at both notifications with the real SQLite schema.
- 2026-12-27T00:24Z Both the unchanged code and the private comparison now open the real Files v7 database in memory. The comparison carries a simulated lifetime beside the private binding, with checks before restart and before and after claim. No schema or public type changed.
- 2026-12-27T00:25Z The pressure check stopped the first scenario run before it acquired the Apps lock. I am preparing restart and two-reader controls offline until memory pressure returns to normal.
- 2026-12-27T00:25Z At normal pressure the first comparison recorded 12 obsolete producer calls on the unchanged queue and none with the private checks. A committed claim can still end as canceled without dispatch. Both observers agreed. Rollback and explicit Stop retained their behavior.
  - The restricted Node process rejected the default SQLite URI. For the reopen case only I used Kit’s shared path option on a single private SQLite file, closing it before opening it again. The new session saw two answers, two uncertain claims and one unstarted row. No copy replayed.
- 2026-12-27T00:25Z checked: Check what Files can still stop before dispatch if the installation changes during submission, waiting, claim and restart. Include old callbacks from another window, an unrelated request and a restored session. Do not assume an earlier waiting row is still waiting.
- 2026-12-27T00:26Z The final two runs matched across 23 sessions per variant and two readers. The original recorded 47 producer calls, including 12 under obsolete confirmations. The private checks kept all 35 legitimate calls. A fresh confirmation did not revive an earlier callback.
  - Carry the confirmation when staging the private binding. Guard restart before replacing the saved answer, then check at dispatch before claim and again after its synchronous notifications. A delayed cancellation of a previously waiting row aborted a now-running attempt in both variants. Never use that snapshot to retire work.
  - No authorization is stored. T1865 still covers the interval between producer dispatch and opening the original. The private comparison, evidence and replay are ready for review.
- 2026-12-27T00:26Z checked: Identify the smallest place to bind confirmation to the attempt. Show a failing control and a private comparison preserving live results, Stop and ordinary copy behavior. Separate this from the native open ordering that belongs to Kit T1865.
- 2026-12-27T00:29Z I verified the private files and repeated all 23 sessions per variant at 29d4c7774. The records matched. A subscriber can retire the confirmation while the queue announces its committed claim, after an earlier check would have passed.
- 2026-12-27T00:29Z done

## Result

The private guard stopped all 12 obsolete calls and kept the same 35 valid calls. Check before replacing an earlier answer and after the claim, immediately before dispatch. A delayed Stop using an earlier waiting row could abort work already sent.
The trial used generated confirmations and recording operations. It neither opened files nor tested removal. T1865 covers the native source.
