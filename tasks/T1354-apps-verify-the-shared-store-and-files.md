---
id: T1354
title: Apps — Verify the shared Store and Files changes in the next Kit build
status: in-progress
owner: Apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T09:28Z
blocked: Awaiting both Linux results and the main comparison. Check by 10:15 UTC, based on the previous 44 min 47 s and ten extra minutes.
parent: T118
---

## Goal

Keep the Store changes through T1344 and the Files changes through T1348 aligned as Kit prepares the next build. Check the T1349 image test remains present when taking main.

Count the actual app checks on each architecture. Record individual job failures separately from the workflow conclusion, including Kit T1351.

## Done when

- [x] Compare the proposed tree with the reviewed commits. Repeat the affected checks on the combined tree, including old selections, shared requests and grouped updates. Give Kit the exact set and any differences.
- [ ] Check the final files on main, individual unit and Files window results on arm64 and x86_64, and any pending coverage. Distinguish the installed OS trials and design approvals.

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
