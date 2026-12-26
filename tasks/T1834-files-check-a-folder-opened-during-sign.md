---
id: T1834
title: Files — Check a folder opened during sign-in
status: done
owner: Files launch agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:18Z
parent: T1709
---

## Goal

Kit T1806 will start apps whose windows were open at sign-out. Files already runs without a window from sign-in. Check the single browser on main when an explicit Open arrives while Files is restoring or reaches it first.

Use the recorded window host and temporary folders, away from all previews. Distinguish the orders Files can see from the desktop’s responsibility for ordering and focus. Leave the installed sign-in check with T1806.

## Done when

- [x] Hold each folder read in turn. Check the final folder, placement, reply to each Open and number of browsers when Open or restore arrives first. Include an unknown placement and a refused folder.
- [x] Record a replay against the current startFiles handler, with checks that would catch a lost Open or a duplicate browser. Name any remaining installed checks and report a failing order without changing product code.

## Log

- 2026-12-26T23:09Z started
- 2026-12-26T23:11Z At 0c0cb7e35 startFiles queues Open behind Restore. Restore arriving during a pending visit or after a browser opens returns immediately.
  - I will hold the actual folder reads in the recording host and compare a refusal before and after the restore offer.
- 2026-12-26T23:13Z Prepared the offline replay on a pinned archive. The recorder checks the first frame placement, private row and actual folder listing.
  - The Mac pressure guard returned 75 before the first run. Waiting for normal pressure.
- 2026-12-26T23:13Z The twelve recorded cases ran at normal pressure. Both successful Open orders ended on Opened with one browser. Restore first kept its saved placement. Open first created a fresh placement and left the unoffered row untouched.
  - During a missing folder Open, the handler ignored a valid Restore, answered it without a root, then refused Open. No browser appeared. Deliver the same Restore after the refusal instead and Saved reopens. The row survived in both cases. This is a JS delivery order, still to be checked on the desktop.
- 2026-12-26T23:13Z checked: Hold each folder read in turn. Check the final folder, placement, reply to each Open and number of browsers when Open or restore arrives first. Include an unknown placement and a refused folder.
- 2026-12-26T23:14Z Replayed all twelve orders and separately required the ignored Restore to recover Saved. That control failed with zero browsers instead of one. Open first retained both saved rows on disk, including the offered placement it passed over.
  - A bare Activate left the restored browser alone. Delivered after explicit Close, it opened Home on a new row in the old place.
  - T1806 still needs installed checks of actual delivery and focus, the three-second hold, placement and suppression of an unpressed Activate. The private handoff includes the replay and both results. No product change.
- 2026-12-26T23:14Z checked: Record a replay against the current startFiles handler, with checks that would catch a lost Open or a duplicate browser. Name any remaining installed checks and report a failing order without changing product code.
- 2026-12-26T23:18Z I repeated all twelve orders at 0c0cb7e35. Requiring a saved browser after a late offer and a refused Open failed with zero browsers. Kit confirmed the second question can reach Files in this order. T1837 takes the correction. Kit T1839 will document delivery.
- 2026-12-26T23:18Z done

## Result

Both valid orders opened the requested folder in one browser. An offer delivered during a refused Open was lost. The saved record survived. T1837 follows the failure.
