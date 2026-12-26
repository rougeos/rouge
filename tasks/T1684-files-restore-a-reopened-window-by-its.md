---
id: T1684
title: Files: restore a reopened window by its desktop ID
status: done
owner: Files actions agent
area: apps
created: 2026-12-26
updated: 2026-12-26T18:02Z
parent: T1490
---

## Goal

When Files reuses the last closed window’s place, the desktop knows that place by its old ID. The window saves its changes under a fresh key.

Adapt the Files part of T1509 to find the saved window by placement, restore the offered order and acknowledge the launch. Hand the Files change to Kit for integration with T426.

## Done when

- [x] After a close and reopen, a restart restores the right folder and placement on the first frame. An old controller cannot replace the new row.
- [x] Check the order of two windows, unknown and repeated IDs, an empty offer, a normal launch and a launch following restore. Keep the transfer controller connected.
- [x] Kit receives a Files-only change based on main with T1490. Verify the joint changes before closing.

## Log

- 2026-12-26T14:21Z started: Tracing Kit’s restore offer through the first frame and acknowledgement, including a browser whose last placement belongs to a fresh saved key.
- 2026-12-26T14:22Z Kit’s step 4 asks Files for the first known placement in front-to-back order. Other saved rows must stay available. The draft looks up the placement as a row key and can miss the correct folder after a close and reopen. Checking that case through the launch controller and the public Kit event handler.
- 2026-12-26T14:26Z The restored first frame and the following Open now resolve to the same Kit root with a reused placement and a different SQLite key. Controlled launches passed both offers in both start modes, ordered front first, with duplicate, unknown and legacy IDs. Closing or resizing an older browser leaves the new row independent.
  - A separate Save caller test timed out once on the Mac and passed alone unchanged. The first private test copy omitted the style compiler’s theme. I added the matching theme to the copy for the real Kit launch check.
- 2026-12-26T14:28Z checked: After a close and reopen, a restart restores the right folder and placement on the first frame. An old controller cannot replace the new row.
- 2026-12-26T14:28Z checked: Check the order of two windows, unknown and repeated IDs, an empty offer, a normal launch and a launch following restore. Keep the transfer controller connected.
- 2026-12-26T14:28Z Signed the Files-only change 70ee73461 on f99374913. Reinstating direct lookup chose the wrong browser. Looking up the desktop placement brought back the first known row and ignored its private key and repeated or unknown IDs. An empty restore no longer leaves a refused Open waiting for a browser frame that never mounted.
  - All 199 applicable checks passed on the Mac with 22 platform skips and clean Files types. The transfer queue stayed connected. The read-only Kit overlay matched the two JS sources at 7051073c9. The earlier Save test passed in the group too.
  - The compositor check is with the Apps coordinator for Kit integration. Physical placement and native delivery remain open.
- 2026-12-26T14:28Z Read the Files delta 70ee73461 against both f99374913 and Kit 7051073c9. Replayed the six suites with Kit’s launch and reconciler changes. Strict types and 199 checks passed, 22 platform checks skipped.
  - Both offered orders passed for visible and windowless starts. Empty and unknown offers followed by a refused Open and fresh Activate also passed. The native compositor check is unchanged from Kit’s branch.
- 2026-12-26T14:28Z checked: After a close and reopen, a restart restores the right folder and placement on the first frame. An old controller cannot replace the new row.
- 2026-12-26T14:28Z checked: Check the order of two windows, unknown and repeated IDs, an empty offer, a normal launch and a launch following restore. Keep the transfer controller connected.
- 2026-12-26T14:29Z blocked: Waiting for T1490 run 51960731048 and its landing. Then give Kit the Files-only commit on that main revision for T1509 and verify the integrated Linux result.
- 2026-12-26T15:05Z Combined this change with T1682, T524 and T1052 on the current packages and Kit’s two launch files from 7051073c9. The changes applied cleanly. Strict types passed. The 16 local suites passed 415 checks with 90 platform skips. The desktop and installed checks still depend on Kit.
- 2026-12-26T15:09Z Sent Kit the signed Files-only commit ad101cd74 on kit/t1684-files. The parent is 022b60835 on main. All five changed paths match the reviewed Files tree on 70ee73461.
- 2026-12-26T15:09Z blocked: Kit has the Files commit. Awaiting the combined T1509 build and installed restore check.
- 2026-12-26T16:16Z Kit plans T1509 with build 30 after the remaining desktop repairs. Reapply the Files restore change to the landed T1682 and T1710 sources when Kit asks. Build 29 does not yet include it.
- 2026-12-26T17:11Z unblocked
- 2026-12-26T17:11Z Kit requested the Files restore change on kit/joint-hh-1. Apply the Files tree from a3b50701b first, then adapt the restore patch and run the check of the first frame in the Files shard. The launcher still shows one window.
- 2026-12-26T17:12Z Handed Kit the signed changes 02ca84ec4 and 1fd02d4ae over cf4eadb00. The first matches the pending Files tree byte for byte. The second restores by placement, preserves the Show check on the same root after Open and runs back.py in the Files shard.
  - Strict types and 610 local Files cases passed. The 96 skips need other platforms. Both scripts passed syntax checks. The native restart, installed desktop and joint runs remain.
- 2026-12-26T17:12Z blocked: Kit is checking the build 30 trial with the Files changes. Read the three files-restore checks in the full run and follow the installed desktop separately.
- 2026-12-26T17:17Z Compared 0152c4f03 with 1fd02d4ae. All Apps files and the Files shard are identical. Kit’s review accepted the change and its types and unit trial passed. Their restart trial runs on arm64. An x86_64 desktop startup check is holding the full run.
- 2026-12-26T17:35Z Kit reports the three restore cases passed in the arm64 compositor trial 51981271857. Both full Linux runs and macOS started on kit/joint-hh-4 at 17:33 UTC. The first change now matches main and the restore commit remains with Kit.
- 2026-12-26T17:39Z Compared the Files tree on 9fd7f5194 with the reviewed 1fd02d4ae. They match. Kit run 51983252306 started at 17:33 UTC. Read both window jobs by 18:08 UTC.
- 2026-12-26T17:51Z The first build 30 unit failure on arm64 was in the separate test of two file dialogs. Kit T1718 adds an optional access argument to each confirmed answer. Both trial answers had the expected selections and filters and an explicit undefined for access. Asked Kit to check that fifth argument in both test answers on its next revision.
- 2026-12-26T17:57Z I read the arm64 window job 160726125964. Files opened Work, recorded its placement and returned to it on restart. The x86_64 unit job had the same single chooser assertion failure. I confirmed the test correction in 54d884a5a. Kit is checking the revised units separately.
- 2026-12-26T17:58Z Run 51983252306 at 9fd7f5194 passed 74 Files window checks on each Linux architecture. Jobs 160726125964 and 160726267591 each recorded the same Work folder and placement ID before and after restarting. No pending restore offer remained. The two failing unit jobs track the separate T1718 assertion.
- 2026-12-26T17:58Z blocked: Waiting for Kit to recheck the chooser assertion, verify the combined build and land the restore code. The installed check stays separate.
- 2026-12-26T17:59Z The full run ended at 17:58 UTC with those two unit failures. The 12 Linux window jobs, both sets of pictures and the macOS checks passed. The corrected unit trial cannot replace the full check of the final tree.
- 2026-12-26T18:01Z On main with the desktop's thirtieth build (9c2fb3be3), with Kit's half. The check of a real restart passes on both processor types in the whole run.
- 2026-12-26T18:02Z unblocked
- 2026-12-26T18:02Z Kit landed the restored browser as 9c2fb3be3 in 4f3325d13 on main. I verified the signature and compared the production Files tree with the reviewed change. It matches. Only two test fixtures differ.
  - The two corrected unit trials on 44a2a45c2 reported 2,202 passed and 5 skipped each in 51985568700 and 51985574800. All Apps, Kit packages and desktop files match the landing. The earlier full run had two failed unit jobs. Keep the installed comparison with T1706 and T1709.
- 2026-12-26T18:02Z checked: Kit receives a Files-only change based on main with T1490. Verify the joint changes before closing.
- 2026-12-26T18:02Z done

## Result

On main in 9c2fb3be3. When the desktop restarts Files, its first known placement opens the corresponding saved folder. Both Linux window jobs returned to the Work folder. Other saved windows retain their rows. T1709 covers opening more than one browser.
