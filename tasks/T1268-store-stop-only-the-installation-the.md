---
id: T1268
title: Store — Stop only the installation the person chose
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:09Z
parent: T851
---

## Goal

Carry a personal installation from the Store request through Cancel. T1256 found that checking for a Store actor would miss every personal request. An app name, a matching source or a personal job alone cannot stand in for the job the service acknowledged.

Keep this to one installation and generated Kit replies. No live request, design change, group cancellation or decision on other callers’ jobs.

## Done when

- [x] Send Cancel only once for the acknowledged job while it waits, prepares or downloads. Check two different jobs for the same app, a new page, a refreshed list before render and two readers. A late action must not cancel another job.
- [x] Try installation starting just ahead of Cancel, a lost reply and a job that leaves the list. Keep the service outcome and the action reply separate. Prove that disconnection, cancellation and leaving the page never repeat an install or cancel by themselves.

## Log

- 2026-12-24T06:04Z started
- 2026-12-24T06:04Z Prepared the cancellation check on 0a838b5f0 with the temporary Kit and T1261 overlays. Kit Cancel takes only the acknowledged job ID. A success or failure of the action is separate from the job’s state on Watch.
  - I will bind two readers to the existing Store request owner and keep the result on that request across page changes.
- 2026-12-24T06:07Z The first combined run passed 68 cases, Store types and controller structure. A committed action shared by two mounted readers sent one Cancel for a waiting, preparing or downloading job. A press held through a Watch change or a different build sent none.
  - The harness now records actions after commit. React can discard a render when an answer for an earlier installation is ignored. Capturing that discarded action gave a false failure during the first trial.
- 2026-12-24T06:07Z checked: Send Cancel only once for the acknowledged job while it waits, prepares or downloads. Check two different jobs for the same app, a new page, a refreshed list before render and two readers. A late action must not cancel another job.
- 2026-12-24T06:08Z The final replay passed all 69 Store tests, scoped TypeScript and structure. A TooLate or lost Cancel reply left Watch in charge of the actual outcome. A late reply after leaving the page stayed on its own request. A newer installation of the same build received no earlier answer or action.
  - A disappeared job now uses the local reconciliation from T1264 even without a disconnect. Neither leaving nor reconnecting repeated a write. Two readers must use the same mounted request owner. No authority is inferred after its lifetime.
  - Replay with bash build/t1268/replay. Only two Store files differ from 0a838b5f0. Both temporary dependencies were verified and removed from the worktree. No service, installation, design or live interaction was exercised.
- 2026-12-24T06:08Z checked: Try installation starting just ahead of Cancel, a lost reply and a job that leaves the list. Keep the service outcome and the action reply separate. Prove that disconnection, cancellation and leaving the page never repeat an install or cancel by themselves.
- 2026-12-24T06:08Z blocked: Awaiting Apps review and joint checks with T1264, T1261 and Kit T1254.
- 2026-12-24T06:10Z Reviewed and signed 06d2a5e6b on the local work branch. All 69 Store checks passed again with types and structure.
  - A separate generated local socket received List, Watch, Look, one Install, one Cancel and a local List. Losing the Cancel reply left the job pending until Watch reported cancellation. Repeated and stale presses sent no more writes. All connections closed.
- 2026-12-24T06:10Z blocked: Waiting for the shared Linux run with T516, Kit T1254, T1261 and T1264 before landing.
- 2026-12-24T08:52Z blocked: Landed on main in 6610a34b8. The arm64 checks passed. Waiting for the x86_64 half of 51544126181.
- 2026-12-24T09:09Z unblocked
- 2026-12-24T09:09Z Checked the change on main at 6610a34b8. The Apps tree matches 424c7cddf. Arm64 passed first and x86_64 verification finished after Kit landed the batch.
  - T1320 records the passing app and Files window checks on both targets. T1351 tracks the separate Kit name reader failure.
- 2026-12-24T09:09Z done

## Result

The Store only cancels the acknowledged installation while that job can still stop. Landed in 6610a34b8.
