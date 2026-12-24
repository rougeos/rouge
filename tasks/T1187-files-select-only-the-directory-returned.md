---
id: T1187
title: Files — Select only the directory returned by New Folder
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:06Z
parent: T634
---

## Goal

T1182 reproduced a second directory taking the name between creation and refresh on Btrfs and ext4. T1177 selected that replacement. Use the directory Kit returns in T1164 to verify the result while the original directory is still open.

Keep the immediate Save operation unchanged. The visible command stays in T634.

## Done when

- [x] Create the named folder under the original parent, then compare it with the returned handle after refresh. Preserve the edit lifetime, the exact name, conflict retries and cancellation. Close every handle.
- [x] Exercise replacement by another directory, unproven creation, failure after creation and normal selection. Verify the real disk cases, document the last possible race and do not retry a write that may have succeeded.
- [x] Review with T1177 and T1164, then verify the combined work on both Linux targets before landing.

## Log

- 2026-12-24T02:36Z started
- 2026-12-24T02:39Z Preparing the independent disk replay with a copy of the existing T1164 module. Plan to repeat the New Folder swap, disappearance, conflict and cancellation on Btrfs and ext4, then verify refusal on FAT.
- 2026-12-24T02:39Z The bound browser editor now uses Kit createFolder, refreshes even on unproven, and compares the still-open child with the exact name through the existing movedItem check. Neither unproven nor a later failed check can retry the operation. Save still uses its direct mkdir path.
  - Files types and whitespace passed. The production candidate has been shared for a separate disk replay.
- 2026-12-24T02:40Z Archived the candidate FolderCache at 55259cb48 and confirmed the other Files and Kit sources match d2bd2d65c. The disk replay checks the raw child is open through the final entry read and closed before the edit settles. The shared slot has been requested.
- 2026-12-24T02:42Z A late notification may be for our own creation. The editor now waits for one pending read and compares the refreshed listing after the identity read and handle closes. An unchanged listing can still be selected. A replaced snapshot or stale cache reports unverified.
  - A second candidate has been passed to the disk replay. The controlled Linux checks are waiting on the shared slot.
- 2026-12-24T02:42Z The first Btrfs run passed the ten initial cases on 55259cb48. While waiting over 100 seconds for another free shared slot, added controlled watch timings and captured 0c5eaf047. Grouping the six short baseline and candidate runs in one request, retaining a separate 30-second bound on each image.
- 2026-12-24T02:43Z The first 120-second local wait ended without a shared Linux slot. Retrying the final candidate with a bounded wait. Files types and whitespace passed. The four focused Mac files passed 136 checks and skipped 60 platform cases.
- 2026-12-24T02:43Z On Linux arm64, the independent disk replay of 0c5eaf047 matched twice. All 29 candidate cases and 15 controls completed on fresh Btrfs, ext4 and FAT images. Original T1177 selected the replacement. This revision returned changed with no selection, including a swap between the two identity reads.
  - After the last read, both pending and completed notifications rejected a changed listing as unverified and accepted an unchanged listing. With the notification held past selection, a same-name swap after the comparison remains possible.
  - A real permission denial after creation returned unverified without retry. Conflict retry preserved the exact corrected name. Disappearance, failed refresh, cancellation and FAT refusal left no selection. All returned children closed and no generated Home descriptors remained.
- 2026-12-24T02:43Z The final Linux arm64 run passed 195 of 196 focused cases in 10.58 seconds. One permissions case skipped because the account could still list the folder. The controlled checks tracked returned handles through failed checks and cancellation, including exactly one close for each new child.
  - The independent Btrfs, ext4 and FAT replay passed 29 candidate cases and 15 controls. Delayed notifications for the original write still selected the folder. A known changed listing did not. A swap after the last identity read with no notification can still change what the name means. Later operations must check their own targets.
  - The two-file patch is with Apps for review. No browser or Save UI changed.
- 2026-12-24T02:43Z checked: Create the named folder under the original parent, then compare it with the returned handle after refresh. Preserve the edit lifetime, the exact name, conflict retries and cancellation. Close every handle.
- 2026-12-24T02:43Z checked: Exercise replacement by another directory, unproven creation, failure after creation and normal selection. Verify the real disk cases, document the last possible race and do not retry a write that may have succeeded.
- 2026-12-24T02:44Z Reviewed and signed 9121cc15d on d2bd2d65c with both T1177 and T1164. The immediate Save creation path is unchanged.
  - The coordinator repeated 29 cases and 15 controls on fresh Btrfs, ext4 and FAT images. All matched. The arm64 Files tests passed 195 checks in 11.38 seconds. The permissions case skipped. A change that arrives after the last observation can still replace the name.
  - Asked Kit to include the change in the next available shared check.
- 2026-12-24T02:44Z blocked: Waiting for the shared Kit checks on both Linux architectures and landing.
- 2026-12-24T02:49Z Kit included the change at 5064ce351 in its next combined tree. Verified that all Apps files match the signed 9121cc15d. Both Linux checks are still pending.
- 2026-12-24T02:49Z Taken into the seventh tree (kit/joint-g0 at 5064ce351). Types clean, Files' plain tests 425 pass.
- 2026-12-24T02:50Z Verified that 5064ce351 in kit/joint-g0 carries the reviewed 9121cc15d change. Applying the eleven Apps changes to main reproduced every Apps file at 5064ce351. The shared Linux checks are still pending.
- 2026-12-24T04:11Z In shared Kit run 51506102329 at 02425fd8d. Applied the 17 Apps changes to main separately and matched the complete Apps source tree. Arm64 was still running at 04:08 UTC. The x86_64 jobs follow it. T1212 tracks the joint follow-up.
- 2026-12-24T05:06Z unblocked
- 2026-12-24T05:06Z Landed as 36fa58330 on main. Compared all of apps and kit at 3687a4105 with the tested 02425fd8d8. Both match. Read the arm64 and x86_64 results of 51506102329. Each passed 630 app tests and 65 Files window checks. Two tests for an absent decoder skipped on each.
- 2026-12-24T05:06Z checked: Review with T1177 and T1164, then verify the combined work on both Linux targets before landing.
- 2026-12-24T05:06Z done

## Result

Files checks the new directory against the handle returned by Kit before selecting it. A replacement or an unconfirmed creation gets no highlight. The Btrfs, ext4 and FAT trials passed 29 cases and 15 controls.
