---
id: T1286
title: Store — Refresh the affected page after another update or a broken connection
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:09Z
parent: T851
---

## Goal

Apply the T1281 finding to the Store controllers. An automatic update, or a removal in another window, can change the installation without a request from this page.

Treat a gap in Watch as a reason to check local state. An unchanged list of jobs after a disconnect cannot rule out an expired operation. Keep the design and real service untouched.

## Done when

- [x] Reconcile fresh completions and lost connections with local List and Access. Cover a changed build, removal, another page and returning during a read. Withdraw stale actions and reports, including while List is slow or fails. No duplicate Look, writes or polling.
- [x] Keep the remembered work bounded, allow overlapping jobs and retain the existing one-reader behavior. Check both an unchanged heartbeat and an unchanged snapshot after reconnect. Verify the joint change with Kit on both Linux targets before landing.

## Log

- 2026-12-24T06:38Z started
- 2026-12-24T06:39Z I’m using T1279 with the T1254 Kit package overlay in a separate worktree. A break in Watch will trigger one local check on reconnect even when the jobs match. A fresh terminal job for another app will wait until its page is visited. Keeping the network lookup tied to an explicit selection.
- 2026-12-24T06:42Z Five new or adjusted checks reproduced the stale state on the signed base. The first implementation passed all 90 Store checks, scoped types and controller structure with a generated service. Checking a newly installed app that was absent from the previous List, including when many unrelated jobs have finished.
- 2026-12-24T06:45Z With a generated service, the original controllers failed seven checks. The revised Store passed all 92 checks, scoped types and controller structure. The additional T1281 replay passed all 113 checks, including the service examples.
  - A new named completion prompts a local read for the affected page. Any observed Watch gap also prompts one, even with identical retained jobs. Two more completions during List cost one follow-up. Late Access and stale presses could not revive old results.
  - The pending app set is bounded by inventory size. Overflow preserves an unaffected current page, including when the inventory is empty and another install later affects this page. No extra Look, write or polling. Removed the Kit test dependency from the worktree.
- 2026-12-24T06:45Z checked: Reconcile fresh completions and lost connections with local List and Access. Cover a changed build, removal, another page and returning during a read. Withdraw stale actions and reports, including while List is slow or fails. No duplicate Look, writes or polling.
- 2026-12-24T06:45Z blocked: Awaiting Apps review and joint Kit verification on both Linux targets.
- 2026-12-24T06:46Z Reviewed the controller and signed 5f69ad732 after c885f9962. Verified the signature and patch. Reran all 92 checks plus 21 trial cases. In a separate socket replay an Update lost its answer, an external update replaced the installed build and a reconnect with empty history revealed a removal.
  - Expired completed rows needed no reread. There was one write, the old Remove did nothing and all connections closed. An empty first response alone cannot date the initial inventory. Requested a shared Kit run after T516.
- 2026-12-24T06:46Z blocked: Waiting for the Kit T1254 group after OS T516, including the Store checks on both Linux targets.
- 2026-12-24T08:52Z blocked: Landed on main in f6b9391af. The arm64 checks passed. Waiting for the x86_64 half of 51544126181.
- 2026-12-24T09:09Z unblocked
- 2026-12-24T09:09Z Checked the change on main at f6b9391af. The Apps tree matches 424c7cddf. Arm64 passed first and x86_64 verification finished after Kit landed the batch.
  - T1320 records the passing app and Files window checks on both targets. T1351 tracks the separate Kit name reader failure.
- 2026-12-24T09:09Z checked: Keep the remembered work bounded, allow overlapping jobs and retain the existing one-reader behavior. Check both an unchanged heartbeat and an unchanged snapshot after reconnect. Verify the joint change with Kit on both Linux targets before landing.
- 2026-12-24T09:09Z done

## Result

The open Store page rereads local installations after an external update or a reconnect. Unchanged heartbeats do not trigger a new read. Landed in f6b9391af.
