---
id: T2255
title: Files — Check the original disk again when a waiting copy gets its turn
status: done
owner: apps-transfer-claim
area: apps
created: 2026-12-28
updated: 2026-12-28T00:23Z
parent: T2031
---

## Goal

A copy may have to wait a second time before it starts when the queue cannot write to its database (T2250). During that pause an external drive can close, return under the same name or become read-only. Check what happens to the waiting copy and its neighbors.

Use the real queue with a disposable database and simulated disks. Reuse the original access checks from T2039 and T2138 where possible. Keep the experiment private. Do not touch real drives or change the window under review.

## Done when

- [x] Compare an uninterrupted request with a changed source or destination during the delay. Include a destination that becomes read-only and the same path on another drive.
- [x] Count which attempts reach the producer, including an unaffected queued transfer. Check the saved history after reopening. Distinguish what needs the real Kit handoff.

## Log

- 2026-12-28T00:15Z started: Tracing delayed claims into the original disk checks. Comparing producer calls and fresh readings on generated inputs.
- 2026-12-28T00:18Z The deferred claim goes back through the queue’s run method. I am comparing the T2138 producer alone with the two T2039 checks around that claim. Counting producer entries separately from handoffs to the generated host.
- 2026-12-28T00:19Z The two drafts agreed on which copies could reach the generated host. A direct copy, unchanged openings after the wait and a read-only source all reached it once each. Replaced openings, read-only or closing destinations and unconfirmed access never reached it.
  - T2039 around the claim prevented six producer entries, including a replacement during the claim notification. A later change during the last identity comparison still needed T2138 in the producer.
- 2026-12-28T00:19Z checked: Compare an uninterrupted request with a changed source or destination during the delay. Include a destination that becomes read-only and the same path on another drive.
- 2026-12-28T00:20Z Two more controls reacquired the database lock for the deferred claim. Neither the replaced destination nor its unaffected neighbor started in that pass. Both readers and a fresh database connection showed both pending rows as unstarted.
  - Across 22 reopens no producer ran. When the writer released in time the unaffected copy ran once in all 20 comparisons.
- 2026-12-28T00:21Z Final replay added idle retirement through queue.cancel. Closing while the database is locked can leave unstarted history instead of a saved cancellation. The unaffected copy still started once if the writer released before the wake.
  - Across 26 trials the drive copy entered the producer 10 times with T2138 alone and 4 with the T2039 checks as well. Each group reached the simulated host 3 times. The neighbor started 24 times. No replay on 26 fresh opens.
  - Private replay and limits in build/t2255. Kit JavaScript used a generated host. Real joint held admission, release and native handoff remain unverified.
- 2026-12-28T00:21Z checked: Count which attempts reach the producer, including an unaffected queued transfer. Check the saved history after reopening. Distinguish what needs the real Kit handoff.
- 2026-12-28T00:22Z I reviewed the combined trial at 77ccc47ff with the private claim change and repeated all 26 cases. The results matched exactly. Each version sent only three valid requests to the simulated copy operation. Reopening all 26 databases started nothing.
  - The unchanged neighbor started once in 24 cases. Both requests stayed unstarted in the two cases with another lock. Test the real volume handoff and release of held items with Kit.
- 2026-12-28T00:23Z done

## Result

The trial checked the original openings on both sides of a delayed claim and caught a later read-only change at handoff. No copy reached a simulated replacement and no transfer ran on reopening. Another database lock can still prevent a start or obscure cancellation. Native disk tests remain with T2031.
