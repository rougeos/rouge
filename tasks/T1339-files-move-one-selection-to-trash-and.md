---
id: T1339
title: Files — Move one selection to Trash and keep its exact Undo
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:26Z
parent: T819
---

## Goal

Use the private Home volume from T1222. Connect the active selection to the reversible Files operations without changing the window or its shortcuts. If the account has no Trash, report that and do nothing.

A changed window, folder or selection while opening Trash must not send a move for another item. Keep a successful move’s Undo tied to that move through a refresh. Use only generated data. Leave deletion, application removal and other volumes out.

## Done when

- [x] Check single selection, repeated presses, old handlers, changed rows and closing while opening Trash. Exercise a missing mount and prove that each opened handle closes on success, refusal and error.
- [x] Check restore with the recorded identity and refusal when a different file occupies the name. Keep the existing user interface and run the controller checks on both Linux targets.

## Log

- 2026-12-24T08:28Z started
- 2026-12-24T08:29Z The cache already checks both views of Home, pins the item and refreshes the listing. The new controller must own the open Trash handle, reject an old selection even before React renders the next one and keep the move result independent of that refresh. Checking whether an ended Files window can still answer a read.
- 2026-12-24T08:30Z FilesWindows.finish stops the window before unmount. Its last saved state can still be readable. I will use the existing window lifetime and check the selection again at the final Kit call. A submitted result must survive a listing refresh. Undo will use the original move evidence independently of the current selection.
- 2026-12-24T08:34Z All eight new controller checks passed with generated Homes and controlled Kit replies. In the first run no move reached Kit after a window, path, row or selection changed during the open, or after selection changed during identification. Repeated Undo kept the numbered target and refused an occupied name. Checking rapid selection changes and real Linux calls next.
- 2026-12-24T08:35Z I reproduced a late state update error when the user explicitly closed the window during a held Trash open. Closing retires its saved row first. Stopping publication to a finished window fixed the reproduction. The new tests distinguish closing, quitting and changing the selection away and back. The Linux arm64 replay is queued.
- 2026-12-24T08:37Z Mac rerun on 1b6fd32e3 passed 91 checks, with 25 Linux cases skipped. Files types and controller structure passed. The additional Undo check now waits for its pending render before closing and resolving the record. No Put Back occurred. The Linux guest is waiting on the shared lock.
- 2026-12-24T08:38Z All three guest slots have been occupied for over two minutes. The Linux attempt is bounded at 220 seconds including the lock. The replay uses the same four source hashes as the Mac pass.
- 2026-12-24T08:38Z checked: Check single selection, repeated presses, old handlers, changed rows and closing while opening Trash. Exercise a missing mount and prove that each opened handle closes on success, refusal and error.
- 2026-12-24T08:39Z The negative control removed only the two checks immediately before Kit. Both regressions then made one stale call each, moving after a selection change and restoring after a close. With the guards present both made zero calls. Review patch 591a0def1 orders the four files as Git does. It reproduces the same source hashes.
- 2026-12-24T08:39Z The first arm64 attempt timed out after 220 seconds waiting for a slot. No test ran. The coordinator has the exact patch and replay. I will make one final bounded attempt under the shared lock.
- 2026-12-24T08:40Z Stopped the second wait while still queued to leave guest slots free for boot work. No guest test began. The two Linux-only Trash tests remain unrun, covering raw names and the disposable Kit Home with the new native controller conflict and stale Undo sequence. Another 23 existing folder cache and window state cases skipped on Mac.
  - The four-file review patch and replay are ready in build/t1339. Mac results in mac2.log, intentional failures in negative.log. No UI or command changes. Both Linux targets stay with the joint run.
- 2026-12-24T08:40Z blocked: Waiting for Apps review and the joint Linux arm64 and x86_64 checks, including the native Trash and Undo case.
- 2026-12-24T08:41Z Replayed the stable four-file patch from 424c7cddf. All 91 applicable checks passed with types and structure. The 25 Linux cases remain for the next joint build.
  - Signed the reviewed code as ab898fbd2. There is no new window action. The account mount, user interface and controls are separate.
- 2026-12-24T08:41Z blocked: Waiting for both Linux results, including the occupied-name case, and landing by Kit.
- 2026-12-24T09:03Z On the combined change through d7ea8942f I ran the real Linux arm64 tests with private generated folders. The occupied-name case preserved the file and kept the exact Undo. All 396 tests passed with no skips. Both hosted checks and landing are still outstanding.
- 2026-12-24T10:26Z unblocked
- 2026-12-24T10:26Z Verified a361d12ac on main at 076c9059f. The Apps tree matches de37be97c. The x86_64 checks finished after landing. T1354 records the jobs and Files window checks on both Linux targets.
- 2026-12-24T10:26Z checked: Check restore with the recorded identity and refusal when a different file occupies the name. Keep the existing user interface and run the controller checks on both Linux targets.
- 2026-12-24T10:26Z done

## Result

The Files controller can move a selected item to Trash and refuse Undo if the original name is occupied. T1355 separately checks the identity that actually arrived in Trash. Landed in a361d12ac.
