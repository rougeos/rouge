---
id: T1426
title: Apps — Separate the reviewed Files, Store and Settings changes from window restoration
status: done
owner: Apps coordinator
area: apps
created: 2026-12-24
updated: 2026-12-24T12:37Z
parent: T118
---

## Goal

The eleventh shared build has passed both architectures. The coordinator has not landed the new window interface yet. T1422 confirmed that Preview requires it. Check which other changes can be delivered with the existing public interface without introducing a conflict for the incoming desktop.

Use the reviewed Files, Store and Settings sources. Keep Preview, the disk reader and all Kit and desktop changes separate.

## Done when

- [x] Compare all fourteen independent changes with the reviewed sources. Check the existing Kit interface and both merge orders locally before deciding whether to run a separate build. Avoid duplicate work if the shared changes have already landed.
- [x] If needed, check a single combined branch on both targets, read the applicable cases and compare the actual result on main. Keep the older delivery status visible in the parent tasks.

## Log

- 2026-12-24T11:53Z started
- 2026-12-24T11:53Z The two Linux results for T1373 were known by 10:59 UTC. At 11:53 the public app sources still match the earlier Kit revision, except for the Files guide. Kit’s message listener has been unavailable since 10:36. T1422 confirms the dependency for Preview. The other fourteen changes have no known dependency on the newer interface.
- 2026-12-24T11:56Z I compared 9c03aea91 with the reviewed 59361cc84. Only the existing Files guide and the one Preview file differ in apps. Kit and desktop match main. The existing arm64 framework ran 849 checks successfully in 21.7 seconds, with two expected skips.
  - Merging 59361cc84 in either order produces the identical tree including the newer guide. Merging the older 1bd7fb761 alone would overlap three Files paths. The newer reviewed tree contains that revision and resolves all three without a manual edit.
- 2026-12-24T11:56Z checked: Compare all fourteen independent changes with the reviewed sources. Check the existing Kit interface and both merge orders locally before deciding whether to run a separate build. Avoid duplicate work if the shared changes have already landed.
- 2026-12-24T11:57Z Pushed kit/t1426-apps at 9c03aea91. Main still points at 5a73ac380. Kit has the results of both merge checks and can proceed with the inclusive revision.
- 2026-12-24T11:57Z blocked: Waiting on run 51579990825 for 9c03aea91. Inspect both Linux targets. Check once at 12:57 UTC if incomplete, 50 minutes plus ten.
- 2026-12-24T12:09Z I reapplied the original fourteen signed diffs to 5a73ac380 using a separate index. The complete result matches 9c03aea91 exactly. The second branch started about 30 minutes after T1388 and finished its arm64 build before the first x86_64 tests ended.
- 2026-12-24T12:17Z I read the arm64 logs in 51579990825 on 9c03aea91. Job 159421896676 passed 849 applicable tests. All 113 additions ran once, with two helper-absence tests skipped. The changing-folder case used 1.6 percent of a core.
  - Job 159421896571 passed the same 65 Files checks, including three correct first draws. The x86_64 build started.
- 2026-12-24T12:36Z The x86_64 unit job 159432580162 passed all 849 applicable Apps tests. Both expected skips and all 113 additional cases match arm64. Waiting for the remaining window checks.
- 2026-12-24T12:37Z I read arm64 jobs 159421896676 and 159421896571 and x86_64 jobs 159432580162 and 159432580125 in run 51579990825. Both passed 849 applicable Apps tests with two expected skips, including all 113 additional checks. All 65 Files cases matched on both targets. The three competing folder starts on each showed the requested entries.
  - All applicable jobs passed in 40 minutes. macOS was omitted by workflow selection. I reconstructed all fourteen changes, verified the signed main merge 6f1f9640f and compared every Apps file with the tested revision 9c03aea91.
- 2026-12-24T12:37Z unblocked
- 2026-12-24T12:37Z checked: If needed, check a single combined branch on both targets, read the applicable cases and compare the actual result on main. Keep the older delivery status visible in the parent tasks.
- 2026-12-24T12:37Z done

## Result

The fourteen reviewed changes to Files, Store and Settings landed in 6f1f9640f. The Apps tree matches the tested revision 9c03aea91. Preview window placement and the live account storage reader remain separate.
