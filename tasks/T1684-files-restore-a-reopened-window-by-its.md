---
id: T1684
title: Files: restore a reopened window by its desktop ID
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-26
updated: 2026-12-26T15:09Z
blocked: Kit has the Files commit. Awaiting the combined T1509 build and installed restore check.
parent: T1490
---

## Goal

When Files reuses the last closed window’s place, the desktop knows that place by its old ID. The window saves its changes under a fresh key.

Adapt the Files part of T1509 to find the saved window by placement, restore the offered order and acknowledge the launch. Hand the Files change to Kit for integration with T426.

## Done when

- [x] After a close and reopen, a restart restores the right folder and placement on the first frame. An old controller cannot replace the new row.
- [x] Check the order of two windows, unknown and repeated IDs, an empty offer, a normal launch and a launch following restore. Keep the transfer controller connected.
- [ ] Kit receives a Files-only change based on main with T1490. Verify the joint changes before closing.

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
