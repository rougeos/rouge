---
id: T1177
title: Files — Keep New Folder attached to the folder where naming began
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:06Z
parent: T634
---

## Goal

In the browser, New Folder reads the current path when the name is submitted. Reproduce what happens if a delayed naming prompt starts in one folder and ends after navigation to another folder, a replacement or a return visit.

Carry the original visit and parent through the prompt. Reuse the existing edit lifetime and the safe creation operation. Keep the browser read-only and the separate Save request unchanged. This is controller work with generated folders.

## Done when

- [x] Confirm a late or canceled naming attempt writes nowhere after navigation, a replacement folder or closing the view. Handle a valid retry after a name conflict, repeat submission and a successful operation followed by a selection failure.
- [x] Check both a controlled prompt and a Linux fixture. Keep the original location and the precise name. Report the point after which cancellation cannot undo a creation. No new UI or live commands.
- [x] Review the implementation, verify both Linux targets in the combined build and land it.

## Log

- 2026-12-24T02:18Z started
- 2026-12-24T02:19Z Reproduced on baddffb8e in generated Linux arm64 folders. Starting in work then navigating to other created the submitted name in other. Leaving and returning to work also created the late name, as did replacing work and refreshing its listing. All three returned selected.
  - The unbound browser edit has no production callers. Its replacement will share the delayed rename lifetime. Save keeps its direct creation entry.
- 2026-12-24T02:22Z The browser now starts a naming editor on the shown listing, verifies its original opaque parent against a newly opened directory and checks cancellation immediately before mkdir. The initial Linux run passed 49 checks. One permission fixture skipped because the test account could still list it.
  - A corrected name survived a sibling change. A replacement at the same byte path, repeat submission and dismissal during the final identity read wrote nothing. A failed selection write returned notSaved and a failed refresh returned unverified.
- 2026-12-24T02:23Z The Linux arm64 replay now returned ESTALE in all three formerly wrong destinations and left both folders empty. Files types and whitespace passed. The focused Mac run passed 114 with 23 skips. Linux arm64 passed 136 with one permission skip.
  - A missing child, a regular file in its place or a failed refresh cannot take selection or invite a retry. Plain mkdir returns no child identity, so a different directory under the same name cannot be distinguished.
  - Cancellation is checked immediately before dispatch to mkdir on the verified open parent. After dispatch it can retire selection but cannot undo the creation. The browser and Save UI are unchanged.
- 2026-12-24T02:23Z checked: Confirm a late or canceled naming attempt writes nowhere after navigation, a replacement folder or closing the view. Handle a valid retry after a name conflict, repeat submission and a successful operation followed by a selection failure.
- 2026-12-24T02:23Z checked: Check both a controlled prompt and a Linux fixture. Keep the original location and the precise name. Report the point after which cancellation cannot undo a creation. No new UI or live commands.
- 2026-12-24T02:24Z Reviewed the signed 089ae2735 on baddffb8e. Repeated the Mac window checks with 38 passing and six skipped. The Linux replay shows three incorrect creations before and three refusals with empty folders afterward.
  - A vanished child or a regular file at the name now prevents selection. A second directory at that name remains indistinguishable because mkdir returns no child identity. The write can still finish in the original directory if it moves after the last check.
- 2026-12-24T02:24Z blocked: Awaiting the shared Kit checks on both Linux architectures and landing. The browser remains read-only until the visible commands in T634.
- 2026-12-24T02:50Z Verified that 490c6b36e in kit/joint-g0 carries the reviewed 089ae2735 change. Applying the eleven Apps changes to main reproduced every Apps file at 5064ce351. The shared Linux checks are still pending.
- 2026-12-24T04:11Z In shared Kit run 51506102329 at 02425fd8d. Applied the 17 Apps changes to main separately and matched the complete Apps source tree. Arm64 was still running at 04:08 UTC. The x86_64 jobs follow it. T1212 tracks the joint follow-up.
- 2026-12-24T05:06Z unblocked
- 2026-12-24T05:06Z Landed as 6776fadbd on main. Compared all of apps and kit at 3687a4105 with the tested 02425fd8d8. Both match. Read the arm64 and x86_64 results of 51506102329. Each passed 630 app tests and 65 Files window checks. Two tests for an absent decoder skipped on each.
- 2026-12-24T05:06Z checked: Review the implementation, verify both Linux targets in the combined build and land it.
- 2026-12-24T05:06Z done

## Result

New Folder rechecks the location where naming began, even if the browser has since returned to the same path. A canceled or retired request cannot create a directory. T634 covers the visible command.
