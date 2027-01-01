---
id: T1153
title: Files — Show the current copy speeds and window controls in the transfer design
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2027-01-01T16:21Z
blocked: Both processors passed the approved window and live queue. Waiting for the Files group to land on main. Installed coverage remains in T797 and T856.
parent: T797
---

## Goal

T797 still shows active window buttons after the last browser closes. Kit now has the control in T858. The sample also computes a group speed separately from the current Files meter. In a separate design branch bring these together before the next look at T797.

Keep every transfer simulated. Preserve the choices under review, including the collapsed strip, the shared window and independent copies. Avoid changing the existing preview until review.

## Done when

- [x] Show how the last window stays open for unresolved work. Keep the controls for returning an individual transfer to the group. Use the shared meter for the full queue and each visible group, including an empty copy.
- [x] Keep the source name distinct from the proposed and final destinations in Keep Both. Draw the result at the usual and narrow sizes and review it in T797.
- [x] After the owner approves, verify with the native windows and live queue under T856. Check keyboard, close and stop paths and Linux on both architectures before landing.

## Log

- 2026-12-24T01:31Z started
- 2026-12-24T01:31Z Comparing the existing simulated transfer design with the current Files queue and Kit window controls. Keeping the registered trial unchanged.
- 2026-12-24T01:33Z The design branch uses the current Files sources and the existing Kit window controls. Matched an available local host. Kit T804 needs only its progress bar source and one export in this worktree.
- 2026-12-24T01:37Z The first 1× light and dark drawings reused the matched host under the Apps lock. The copy rates are 123.5 and 41 MB/s. The all-job strip and the group show 164.5 MB/s, including one active empty copy with no speed label. Correcting the short byte unit in that row.
- 2026-12-24T01:39Z The original and proposed names are separate in each conflict. Keep Both updates only the destination and the simulated Documents listing. The normal frame drew in 1.8 seconds. The following minute had 0 to 6% CPU idle, so the remaining offscreen drawings are waiting without a lock.
- 2026-12-24T01:41Z Drew nine states at 1× in both appearances, including the last browser closed, a detached move and Keep Both. With both Show All and Collapse present, the group subtitle dropped the speed unit. The count now moves to the title in that arrangement. Repeating these drawings when memory pressure clears.
- 2026-12-24T01:42Z The revised 1× set drew nine states in light and dark in 5.0 seconds. With the archive separate, the toolbar now shows 123.5 MB/s, the separate move shows 41 MB/s and the strip shows 164.5 MB/s. The retained PDF names both the original and the final Documents destination.
  - With no browser, unresolved transfers have dimmed close and minimize controls. Rejoin remains available. A detached frame still overlaps the group at the compact size. These are simulated starting states only, awaiting design review.
- 2026-12-24T01:42Z checked: Show how the last window stays open for unresolved work. Keep the controls for returning an individual transfer to the group. Use the shared meter for the full queue and each visible group, including an empty copy.
- 2026-12-24T01:42Z blocked: Waiting for Apps review of the separate design and the T797 handoff. Native checks follow design approval.
- 2026-12-24T01:43Z Reviewed the normal and compact frames, including a completed Keep Both copy, at 6c1aa5d18. Registered three examples in T797. The local Kit T804 progress bar overlay is separate from the signed Apps change.
- 2026-12-24T01:43Z checked: Keep the source name distinct from the proposed and final destinations in Keep Both. Draw the result at the usual and narrow sizes and review it in T797.
- 2026-12-24T01:43Z blocked: Waiting for T797 design review before native window and queue verification in T856.
- 2026-12-27T03:46Z D550 settles the presentation in T797. Check the same queue in one shared window and its sidebar summary. Independent windows for individual transfers are out of scope.
- 2026-12-30T14:40Z The owner approved T797. I checked the joint Files branch at 6573c9eb49. It uses one window with a sidebar summary and includes the Keep Both and last-browser cases.
  - The window test uses a recording host. D550 supersedes the earlier controls for splitting transfers into separate windows.
- 2026-12-30T14:40Z blocked: Waiting for the native T856 and T797 checks with T2779. Verify keyboard, Close, Stop and Keep Both on both Linux architectures before landing.
- 2026-12-30T15:47Z assigned: apps-coordinator
- 2026-12-30T15:47Z T2779 landed in desktop 81. The transfer window on b82ccd1fc3 requests animated resizing and the browser does not. The combined window test passed. Added keyboard, Stop, Close and Keep Both to the native T797 check.
- 2026-12-30T15:47Z blocked: Waiting for the T797 Linux window trial on both processors, including keyboard, Close, Stop and Keep Both. Check that people can tell conflicting files apart before acting.
- 2026-12-30T16:05Z I saw the two identical proposed names in the arm64 window. Marking the proposed name alone is insufficient when the source may move. Tab and Stop worked and the original files were intact. No one-second rate was available for a 32 MiB file.
- 2026-12-30T16:06Z Started the x86_64 transfer trial in gh-52787810558. It uses a larger regular file when space allows, checks whether the window displays a measured speed and again checks for ambiguous file choices. Review by 16:21 UTC.
- 2026-12-30T16:09Z In gh-52787810558 the x86_64 window sampled the six-file batch for 4.06 seconds. A 1,536 MiB file and the total both read 284.4 MB/s in the saved picture. Stop canceled only F.bin. Both Keep Both rows still concealed their source. Repeat this longer transfer on arm64 for the missing speed evidence.
- 2026-12-30T16:09Z blocked: Waiting for the arm64 rate check gh-52788329136 by 16:24 UTC and for the conflict labels in T797. Both Linux trials found a copy and a move with the same proposed name hard to tell apart.
- 2026-12-30T16:12Z I checked the arm64 pictures and results from gh-52788329136. The 1,536 MiB batch sample lasted 5.42 seconds. Both the copying row and the total showed 253.5 MB/s. Stop canceled F.bin alone. The check failed only on the two live conflicts with indistinguishable sources.
- 2026-12-30T16:12Z blocked: Waiting for the T797 conflict labels. Both processors now have real speed, Stop, Close, keyboard and Keep Both evidence. Repeat after the wording is approved, then verify on an installed desktop.
- 2026-12-30T22:29Z checked: After the owner approves, verify with the native windows and live queue under T856. Check keyboard, close and stop paths and Linux on both architectures before landing.
- 2026-12-30T22:29Z I verified the native Files window with the live queue after the owner approved T797 iteration 17. At eff6f969eb the two trials gh-52852556837 and gh-52852556627 each passed 549 checks and the window scenarios. The total matched the row rate, Stop canceled one file, and the last window stayed open. Tab and Space chose North. South advanced to Same 3.txt and stayed pending.
- 2026-12-30T22:29Z blocked: Both processors passed the approved window and live queue. Waiting for the Files group to land on main. Installed coverage remains in T797 and T856.
- 2027-01-01T15:02Z All three Done when lines are ticked and the Files group is on main. The installed coverage it names stays with T797 and T856, which cannot run until Files can start a transfer. Nothing else is open here.
- 2027-01-01T16:21Z Comes to main with Copy and Paste in Files (T3072), which brings over the approved transfer window.
