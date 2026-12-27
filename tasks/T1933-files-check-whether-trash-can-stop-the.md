---
id: T1933
title: Files — Check whether Trash can stop the installation shown in Apps
status: done
owner: Files actions agent
area: apps
created: 2026-12-27
updated: 2026-12-27T03:13Z
parent: T771
---

## Goal

Check whether Files can use the same cancellation contract as the Store in T1268. Keep this a private replay with simulated service replies. T772 covers the appearance of the row.

The owner in T772, 27 December 2026

“I don't love having 3 states here. Could we get around it by letting the user select installing apps? They won't be able to run those, but could move to trash and that would cancel the install.”

## Done when

- [x] Identify which current job Files can safely stop, including a job started in the Store, and what happens when it is too late or the service changes.
- [x] Replay a delayed action against completion, a replacement job, and an update. Show that a stale Trash action never becomes uninstall, removal of data, or a request to cancel the replacement. Identify any missing service or Kit contract.

## Log

- 2026-12-27T03:08Z started: Checking the Store and app service cancellation contract against an installing row in Files. I will replay only generated jobs and simulated replies.
- 2026-12-27T03:08Z OS checks the caller’s account and sandbox at connection. Cancel takes only the job ID. Job lookup and the transition to installing share a lock. Watch includes the app ID and source but no caller app or reviewed commit.
  - This lets Files offer to cancel a specific personal installation shown in Watch, including one started in Store. Restricting the action to Store callers would require more information.
- 2026-12-27T03:09Z The first replay passed. Store started a generated install through its inventory and action controllers. Files saw it on an independent Watch with no Store receipt. Two Files readers shared one Cancel for that exact job. Store finished on Watch and reread List.
  - Store correctly withheld Cancel on a newer personal job for the same app and source. The proposed Files action belongs to a fresh selection of that visible job.
- 2026-12-27T03:10Z Replay passed. Each of waiting, preparing and downloading allowed one Cancel by job ID across two Files readers. The proposed action rejected 16 other snapshots, including an update group and its app and shared parts. Completion and a replacement retired stale actions.
  - An in-flight request hit TooLate when installing had started or the first job was retained as done. An expired ID hit UnknownJob. Neither retargeted the new job. Lost replies, disconnect, restart and close made no automatic writes.
- 2026-12-27T03:10Z checked: Identify which current job Files can safely stop, including a job started in the Store, and what happens when it is too late or the service changes.
- 2026-12-27T03:11Z A separate control used the Files removal session with a generated installed copy. Looking up the app ID after completion opened a removal question that could offer deleting data. The installation gesture must have its own action. The real Store controller could still offer its own Cancel until Watch changed.
  - No additional Kit or OS field is needed to cancel the personal installation shown. Watch cannot prove Store origin or report another client’s pending cancellation. Reproducible steps and simulated results are in build/t1933/README.md and final.log.
- 2026-12-27T03:11Z checked: Replay a delayed action against completion, a replacement job, and an update. Show that a stale Trash action never becomes uninstall, removal of data, or a request to cancel the replacement. Identify any missing service or Kit contract.
- 2026-12-27T03:11Z The first policy retired the menu on each new Watch snapshot, even a change of download percentage. I am checking a second version that preserves a continuously eligible job through progress and retires a changed target before a press.
- 2026-12-27T03:12Z Keep a menu usable while the same selected job stays eligible. One action survived waiting, preparing, a different runtime source, 101 download percentages and an unrelated job. It sent one Cancel. The first trial would have refused it.
  - The revised replay checks the current Watch at dispatch and retires the action on the first interruption, before rendering. A gap, changed app source, installing, update or replacement followed immediately by restoration could not revive it. Reconnection with the original job also required a fresh action. See build/t1933/progress.log.
- 2026-12-27T03:13Z I repeated the original and revised replays and checked the system service. The service looks up the exact job under the lock that protects the start of installation. A stale press cannot target the next job.
  - The second replay kept one menu usable through 101 percentages. It retired the action when the job changed or became unavailable. No removal calls. Kit has the result and the limit on canceling.
- 2026-12-27T03:13Z done

## Result

A dedicated action can cancel the selected installation by job ID before it starts applying. Keep it separate from uninstall and deletion of retained data. Use the current job after a fresh selection, and retire an old action on completion, replacement or disconnect.
This replay exercised Store and Kit code with a simulated service and proposed Files actions. No live installations changed. T771 covers the design.
