---
id: T1155
title: Files — Should a recovery copy finish if the app is removed or reinstalled?
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2027-01-01T15:02Z
blocked: Waiting for OS T770 on an installed image to try removal and same-build reinstall during a real copy. T2655 tracks changes outside the service, including a manually deleted data folder.
parent: T771
---

## Goal

A person confirms Show App Data, selects a large saved file and copies it to Documents. While the copy is running, the app is removed with its data or installed again. Decide when the original confirmation stops applying to that copy.

The check before a copy starts is separate. A changed installation closes the old view, and a copy must never switch to a different source or remove a document that has already appeared.

## Choice

You start copying a large video from Show App Data to Documents. Before it finishes, you remove the app and its data or reinstall the app. Should the video still arrive?

I recommend letting that copy finish from the original file you chose. This preserves an intentional recovery even if it was your last copy. The old view closes and any further copy requires a new confirmation.

Stopping it instead would mean the app service and Files have to agree on the final step before the video appears. Neither approach would delete a document already in Documents.

1. Let an authorized copy finish from the original file
2. Stop a pending copy if the installation changes or the app is removed

Lean: 1

## Answer

- 2026-12-26T12:05Z option 1: Let an authorized copy finish from the original file

## Done when

- [x] Record the owner’s choice alongside D525 and tell Kit and OS what is needed for the copy and removal operations.
- [ ] Keep the approved source pinned and the destination exclusive. Verify removal, reinstall, a conflicting name and a late cancellation against the chosen behavior.

## Log

- 2026-12-24T01:34Z started
- 2026-12-24T01:34Z asked: You start copying a large video from Show App Data to Documents. Before it finishes, you remove the app and its data or reinstall the app. Should the video still arrive? I recommend letting that copy finish from the original file you chose. This preserves an intentional recovery even if it was your last copy. The old view closes and any further copy requires a new confirmation. Stopping it instead would mean the app service and Files have to agree on the final step before the video appears. Neither approach would delete a document already in Documents. (1: Let an authorized copy finish from the original file; 2: Stop a pending copy if the installation changes or the app is removed)
- 2026-12-24T01:38Z OS agrees that the file opened at the start of a recovery copy can be read through the end. Even erasing the saved data moves its folder aside first. The owner choice remains open.
- 2026-12-26T12:05Z answered: option 1 (Let an authorized copy finish from the original file)
- 2026-12-26T12:08Z Owner, 26 December 2026
  - “Let an authorized copy finish from the original file”
  - Keep reading the original open file through removal or reinstallation. Close the old view, keep the destination exclusive and require fresh authorization for another copy.
- 2026-12-26T12:23Z checked: Record the owner’s choice alongside D525 and tell Kit and OS what is needed for the copy and removal operations.
- 2026-12-26T14:44Z Checked the platform work after the decision. OS T770 includes the original open file through removal. Kit T1331 must tell Files about a new installation even if the app list looks identical. Neither service is available yet.
- 2026-12-26T14:44Z blocked: Waiting for OS T770 and Kit T1331 to check the authorized copy across a real removal and reinstall.
- 2026-12-27T00:21Z T1862 reproduced a pending lookup and an already-open copy with identical progress in the ordinary queue. Retire unopened attempts when the app changes. Recheck a waiting request, Retry and Keep Both before any new open.
  - Kit T1865 covers the original open file. T770 and T1331 cover changes of installation, which may leave file and folder identities intact.
- 2026-12-27T00:21Z blocked: Waiting for OS T770 and Kit T1331 and T1865 to verify an authorized copy across real removal and reinstall.
- 2026-12-27T00:29Z T1867 showed where the queue can still stop a recovery attempt. Check the confirmation before Retry or Keep Both replaces the prior result, then again after claim notifications and before dispatch. A delayed Stop based on a waiting row can catch a live copy. The recording trial cannot establish when the native source opens.
- 2026-12-27T00:34Z Kit T1865 proposes opening the original, asking the service for a fresh reading after the open, then passing that same file to the copy. OS confirmed the required ordering for installation identifiers. A response from an earlier read cannot authorize a new request.
  - A removed app can keep the same identifier, so compare the status as well. Check a built-in app against the current data folder after a reset. Once verified, removal leaves that copy running. The person can still press Stop.
- 2026-12-27T00:36Z T1872 covers the new distinction between an installed app and kept data with the same identifier. It also checks what a reset means for a built-in app before the checked file goes to the copy.
- 2026-12-27T00:42Z I repeated T1872. The producer must compare the current status as well as the installation identifier. For built-in apps, compare the current named data root with the one held for the visit. The trial kept the original open through removal. Its service answers and the worker’s duplicate were generated.
- 2026-12-27T02:41Z Kit included T1865 in the next combined run. I checked the new call in ceb98d1c3. For a recovery copy, open the source once, read the current app and data-root state again, compare it and pass the open file to copyWithoutReplacing. The usual copy can still take a directory entry.
- 2026-12-27T04:24Z Kit T1865 landed in ac14b9de7. T1948 now compares the simulated handoff with the open file API using generated files. Real removal still depends on OS T770 and Kit T1331.
- 2026-12-27T04:24Z blocked: Waiting for OS T770 and Kit T1331 before checking a removal and reinstall with an authorized recovery copy.
- 2026-12-27T04:27Z T1948 reproduced the original file result with the actual Kit reader and a temporary change at the Files copy call. Only the app’s state was simulated. A name lookup after replacement correctly refused to copy the other file.
- 2026-12-29T20:47Z Reviewed Kit’s fresh reading and change notices at a537b565bc. For a new copy, open the original file, read the installation again and compare its status and identity before passing that same open file to the copy. A changed or incomplete answer cannot authorize a new copy.
  - The service watch misses a manual reinstall or a deleted retained folder. Kit has asked OS for a way to detect these changes. T1865 covers the file already open. The installed removal and reinstall trial remains pending.
- 2026-12-29T22:10Z Kit T1331 landed in desktop 76 at 87ec495aa9. Compared the installed app reader and change notices with the version reviewed at a537b565bc. They match.
  - Take the watch mark before reading. Discard pending authorizations on a changed installation or a lost watch. A fresh read must still match after opening the source. Preserve the already authorized open file through removal.
- 2026-12-29T22:10Z blocked: Waiting for OS T770 on an installed image to try removal and same-build reinstall during a real copy. T2655 tracks changes outside the service, including a manually deleted data folder.
- 2026-12-29T22:37Z OS accepted app records at f9c4cfdfea for image 31. The service may return an unknown data reading during installation or after 2,000 entries. An unknown answer must preserve the warning and cannot authorize a new copy. Waiting for that image.
- 2026-12-29T22:40Z The data warning and authorization are separate. The data flag alone never authorizes a copy. Compare the current installation, app status and data root after opening the file, even when the service cannot count the data.
- 2027-01-01T15:02Z Image 40: cannot be seen installed. Files has no recovery copy and no way to start any copy, so removal and reinstall during one cannot be tried.
