---
id: T1354
title: Apps — Verify the shared Store and Files changes in the next Kit build
status: done
owner: Apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T10:26Z
parent: T118
---

## Goal

Keep the Store changes through T1344 and the Files changes through T1348 aligned as Kit prepares the next build. Check the T1349 image test remains present when taking main.

Count the actual app checks on each architecture. Record individual job failures separately from the workflow conclusion, including Kit T1351.

## Done when

- [x] Compare the proposed tree with the reviewed commits. Repeat the affected checks on the combined tree, including old selections, shared requests and grouped updates. Give Kit the exact set and any differences.
- [x] Check the final files on main, individual unit and Files window results on arm64 and x86_64, and any pending coverage. Distinguish the installed OS trials and design approvals.

## Log

- 2026-12-24T09:15Z started
- 2026-12-24T09:16Z Compared kit/joint-j0 at 0ed711584 with the signed work. T1337, T1340, T1344, T1339, T1343 and T1345 match exactly. T1348 arrived later, as did T1349 on main.
  - Adding just those two to the proposed build yields Apps tree 066e87398, identical to applying the seven product commits to main 246585f2b. Checking the combined files on Linux arm64 now.
- 2026-12-24T09:17Z Linux arm64 with the combined Apps tree passed strict types, structure on 56 sources and 606 checks in 26.26 seconds with no skips. The 23 Update and 23 Update All traces were identical to both earlier T1344 runs.
  - The proposed tree at 0ed711584 has a desktop workflow. A Kit run with all the Apps changes still needs to follow.
- 2026-12-24T09:17Z checked: Compare the proposed tree with the reviewed commits. Repeat the affected checks on the combined tree, including old selections, shared requests and grouped updates. Give Kit the exact set and any differences.
- 2026-12-24T09:17Z blocked: Awaiting the Kit build that includes the reviewed changes and the main image test. Kit has the exact tree and arm64 measurements. Both hosted Linux results and main comparison remain.
- 2026-12-24T09:23Z Kit started 51554349968 and desktop 51554354837 on kit/joint-j0 at be8139882 at 09:20 UTC. All Apps files and the lockfile match the combined check exactly.
  - T1315 changed launchers. Files retains D-Bus activation and other apps leave it out. Kit has assigned the intermittent name failure to T1358.
- 2026-12-24T09:23Z blocked: Awaiting both Linux results and the main comparison. Check by 10:15 UTC, based on the previous 44 min 47 s and ten extra minutes.
- 2026-12-24T09:28Z Identified all 50 additional app checks by name in the local result. As a control the same log reader counted 736 applicable checks per target in the previous run and refused the failed x86_64 job despite the green workflow.
- 2026-12-24T09:41Z The arm64 unit job passed 787 app checks with two inapplicable decoder cases skipped. The initial list of additions missed Quit before unmount, a new input to an existing Open check. Compared every heading with the previous build. All 51 additional checks passed locally and here, with no old headings lost. All 65 Files window checks passed.
  - The desktop workflow passed. The framework run has four launcher failures in arm64 job 159335885070. Both xdg-open windows failed all ten attempts. Opening a file or folder gave status 3. Sent this to Kit. The x86_64 result and a green build are outstanding.
- 2026-12-24T09:41Z blocked: Four launcher failures in the arm64 framework run. Kit has the job and symptoms. Awaiting the other target and a corrected build before landing.
- 2026-12-24T09:44Z Kit started 51558020255 on de37be97c at about 09:42 UTC. The test image now supplies file, needed by xdg-open. Apps tree 066e87398 and desktop code match the first run. The other Kit diffs are comments and documentation. T1370 is rechecking the specific Files contract.
  - This supersedes the 10:15 check on the original run.
- 2026-12-24T09:44Z blocked: Check the replacement run by 10:37 UTC, allowing the usual 45 minutes plus ten. Then compare with main. Reuse desktop 51554354837 only for the unchanged inputs.
- 2026-12-24T10:06Z Kit landed the seven changes through 076c9059f before the x86_64 results. Verified the Apps tree matches de37be97c, including T1349. Only Kit documentation differs in the framework comparison.
  - Replacement arm64 logs passed 787 app checks with two decoder skips, all 51 additional headings and all 65 Files window checks. The last of 62,718 files was named after 2.3 seconds. No x86_64 log available yet.
- 2026-12-24T10:06Z blocked: Landed on main. Check the remaining x86_64 results on 51558020255 by 10:37 UTC before closing.
- 2026-12-24T10:26Z 51558020255 succeeded on de37be97c. All 30 jobs passed. Both Linux logs include all 51 new checks, 787 applicable app passes, two decoder skips and 65 Files window passes. All three launch races on each target opened the requested folder.
  - On x86_64 the directory test named the last of 97,430 files after 2.8 seconds. The earlier desktop run 51554354837 covers the same desktop sources. The Apps tree on main at 076c9059f matches the tested tree.
- 2026-12-24T10:26Z unblocked
- 2026-12-24T10:26Z checked: Check the final files on main, individual unit and Files window results on arm64 and x86_64, and any pending coverage. Distinguish the installed OS trials and design approvals.
- 2026-12-24T10:26Z done

## Result

All seven changes landed by 076c9059f. Both Linux targets passed 787 applicable app tests and all 65 Files window checks. Each skipped two inapplicable decoder cases. The 51 additional tests passed on both.

The x86_64 checks finished after landing. These checks cover the controllers and existing windows. They do not verify the installed app service or an unapproved design.
