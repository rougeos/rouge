---
id: T1348
title: Files — Stop a stale Open or default choice when its browser closes
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:26Z
parent: T644
---

## Goal

T1300 found a retained callback that can read missing window state or reach Kit during browser close. T1339 and T1343 give the controller the lifetime of the exact browser that held the selection.

Use that lifetime for documents, groups and viewer choices. Leave any request already given to Kit alone. Keep the visible folder actions, desktop protocol and default policy unchanged. Use generated files and replies.

## Done when

- [x] Replay the close gap with an actual FilesWindows instance before and after the change. Cover a suspended selection, one document, a group, viewer lookup, saving a default, cancellation and a replacement window. Check failed deletion and Quit. No new calls or missing-window exception from a closed browser.
- [x] Keep submitted launches independent of closing. Count press use, exact names, group order, default writes and effects on another window. Verify types, structure and applicable checks on both Linux architectures. Separate forced callbacks from native input.

## Log

- 2026-12-24T08:55Z started
- 2026-12-24T08:56Z Replayed T1300’s 70 generated cases on signed c1cc6dbac. Forcing held document callbacks in the close turn raised Unknown Files window, sent a group or gave up a pending launch. A refused row deletion left the default action able to send Open and Save. There was no new launch from an ordinary queued response. Installed-app actions are a separate T1345 control.
- 2026-12-24T08:59Z Six focused cases fail on unmodified c1cc6dbac. All 65 prior Open checks pass. A queued selection spent its captured press after Quit while the saved row still existed. The other failures cover reading a deleted row, a default choice on failed deletion, a retained group and two stale Cancel callbacks.
- 2026-12-24T09:00Z With browser close guards, 71 Open checks passed, including both replacement paths. Files types and the three controller structure checks passed. Table, navigation and window checks had 68 passes and 11 platform skips on macOS. The 70-case Kit JS replay left every submitted document launch alone and spent no retained press after close.
- 2026-12-24T09:01Z Expanded the replay to 74 cases on each version with a held viewer lookup and a deliberately reentrant host. Closing during the Open call preserved that request but stopped a later default write. If both calls had already reached Kit, neither was canceled. The separate installed-app control can still start or give up through forced pre-unmount callbacks. No live input or visual wiring was exercised.
- 2026-12-24T09:01Z checked: Replay the close gap with an actual FilesWindows instance before and after the change. Cover a suspended selection, one document, a group, viewer lookup, saving a default, cancellation and a replacement window. Check failed deletion and Quit. No new calls or missing-window exception from a closed browser.
- 2026-12-24T09:02Z Review ready in build/t1348, four unstaged files on c1cc6dbac. Patch SHA-256 c25e500f006b754fc5c75243e60888d7ebec21aa626f039b0f1f9cfbfa15aec3. The visible Files table still opens folders only. Joint Linux checks remain pending.
- 2026-12-24T09:02Z blocked: Awaiting Apps review and joint Kit verification on both Linux architectures.
- 2026-12-24T09:03Z Reproduced the six failures, then ran with d7ea8942f and the proposed changes. All 139 applicable tests passed with 11 Linux skips. The separate replay ran 74 before and 74 after. I verified that closing during Open retained that launch and stopped the later preference write.
  - Signed 00bc55df4 after T1345 and sent to Kit. The read-only table still opens only folders.
- 2026-12-24T09:03Z blocked: Awaiting the two Linux results and Kit landing. The native press and real viewer are separate.
- 2026-12-24T09:04Z The signed combined change passed an additional 178 out of 178 checks on local Linux arm64. That includes the six new regressions and T1345 in the same run, strict types and the 43 Files sources. The Kit workflow and native input checks are separate.
- 2026-12-24T10:26Z unblocked
- 2026-12-24T10:26Z Verified 03ad46320 on main at 076c9059f. The Apps tree matches de37be97c. The x86_64 checks finished after landing. T1354 records the jobs and Files window checks on both Linux targets.
- 2026-12-24T10:26Z checked: Keep submitted launches independent of closing. Count press use, exact names, group order, default writes and effects on another window. Verify types, structure and applicable checks on both Linux architectures. Separate forced callbacks from native input.
- 2026-12-24T10:26Z done

## Result

Files retires unsubmitted Open and default choices on close. Work already handed to Kit remains independent. Landed in 03ad46320.
