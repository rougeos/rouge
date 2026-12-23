---
id: T913
title: Store — Follow the installed apps and their sources as a catalog changes
status: done
owner: Store inventory agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:50Z
parent: T508
---

## Goal

Read the account’s installed apps with Kit T817 and use that answer to select the matching access report in T885. Keep the app page on the source the person chose, even when the installed build came from another source. Keep missing update information distinct from a known result.

Exercise a source refresh with generated service replies. Keep the existing T508 design open for review. The choice of a persistent catalog index stays in T892.

## Done when

- [x] Check List and the page’s Look and Access calls together. Cover a missing source, offline results, simultaneous image and account copies, and a delayed reply after changing apps or refreshing.
- [x] Demonstrate that listing thousands of records does not start one access request per row. Check that a failed refresh preserves the last known result as stale without repeating the request.
- [ ] Review the nonvisual controller and its checks on both Linux targets before landing. Record any remaining T807 service or image dependencies.

## Log

- 2026-12-23T16:32Z started
- 2026-12-23T16:33Z Read the T817 List, Look and Access contract and T885. List identifies the active copy by place and records image presence separately. The source may no longer be listed. Rehearsing a single list reader and one selected page. An explicit reread will retire both reports, including on an unchanged build.
- 2026-12-23T16:35Z The first controller trial and 11 generated tests passed. Reading 5,407 records caused one List. Opening the selected page made one Look for the chosen source and one Access for the active copy, including an account copy also present in the image. Disabled and absent offer sources stayed distinct.
  - Retiring the page while rereading prevented an older offer or grant from becoming active after a failed List. Responses at the same catalog path, timestamp and commit were read again. Testing source switches and changed installation replies next.
- 2026-12-23T16:36Z The completed two-file draft passed all 12 Store workspace tests, strict Store type checking, the lock check for 29 workspaces and the diff check. A source switch retired Look without duplicating Access. A reply for a replaced installation reported changed. Sent for review.
  - The replies use T817 readers with generated data. Still needs the T807 service, the catalog mount in the image and both Linux checks. No preview changes or storage choice.
- 2026-12-23T16:36Z checked: Check List and the page’s Look and Access calls together. Cover a missing source, offline results, simultaneous image and account copies, and a delayed reply after changing apps or refreshing.
- 2026-12-23T16:36Z checked: Demonstrate that listing thousands of records does not start one access request per row. Check that a failed refresh preserves the last known result as stale without repeating the request.
- 2026-12-23T16:36Z Signed local 666197e05 on kit/t913-store-inventory from 2b074cd70. Only useStoreInventory.ts and appAccess.test.mjs changed. The approved diff matched the commit and the worktree is clean. The focused command npm test --workspace @rouge-apps/app-store passed all 12 tests. No push or hosted run.
- 2026-12-23T16:36Z blocked: Waiting for shared Kit checks of 666197e05 on both Linux targets before landing. The generated controller covers T817. Live availability still depends on T807 and the image.
- 2026-12-23T16:37Z Checked the signature, compared 666197e05 with the reviewed change and read the 12 passing results. Sent the commit to Kit for the next shared check.
- 2026-12-23T16:37Z The trial reuses one current copy when both the image and the account supply the app. A source switch reuses the query for that installed copy and retires only the old offer. Catalog and permission changes still require an explicit reload.
- 2026-12-23T16:42Z Kit accepted 666197e05 for the next shared workflow. Both Linux results remain outstanding.
- 2026-12-23T16:43Z unblocked
- 2026-12-23T16:43Z Kit tests the service reader over a socket. The Store checks currently inject the reader result. Checking the complete controller and real reader together on a private generated service before the image is available.
- 2026-12-23T16:43Z Confirmed the Store tests replace callService and the Kit socket tests call the reader separately. Combining both in a local replay with generated records.
- 2026-12-23T16:45Z The controller using its default callService passed over a private Kit socket on 666197e05. One List carried 5,407 records in 864,329 bytes of JSON. Switching source reused Access and switching apps closed three pending sockets. Same-build grants changed after reload. A missing socket preserved stale inventory and withheld the page until explicit recovery.
- 2026-12-23T16:45Z Two complete runs passed, 22 socket calls each. Look reported beta despite a stable source default, while the installed copy stayed on stable from another source. Both wrong-source replies reported changed. A second reload canceled a pending List. An Offline reply left the inventory stale until explicit recovery. No source changes or live service checks.
- 2026-12-23T16:45Z blocked: Awaiting shared Kit checks of 666197e05 on both Linux targets. Live service and catalog mount checks require T807 and the image.
- 2026-12-23T16:47Z Replayed the socket check on 666197e05. All 22 calls completed or were canceled as expected. Confirmed that a stale answer keeps the list visible without making access claims on the selected page.
- 2026-12-23T17:08Z blocked: Verified that the reviewed patch is in Kit run 51389935984 on kit/joint-j4 at 6aef276f4. Waiting for both Linux targets by 18:07 UTC.
- 2026-12-23T17:10Z blocked: Kit 51389935984 at 6aef276f4 stopped before Apps tests. The arm64 renderer build was missing material_filled. Notified Kit and requested new checks on both Linux targets.
- 2026-12-23T17:16Z blocked: Kit corrected both renderer initializers and started 51391698860 on c52558028. Confirmed no Apps files changed. Check both Linux results by 18:21 UTC.
- 2026-12-23T17:44Z blocked: Run 51391698860 on c52558028 passed Apps on arm64. Kit’s first-size check could not find the compositor. x86_64 was skipped. Kit has the failure and the request for the next run.
- 2026-12-23T17:44Z All 12 Store checks passed on arm64, including ignoring a delayed older catalog reply after a newer List failed. T931 still needs the installed service.
- 2026-12-23T17:45Z blocked: J5 51395703930 on e9e1406d4 moves the first-size check to the shard with a compositor. No Apps files changed. Waiting for both Linux targets by 18:40 UTC.
- 2026-12-23T17:47Z blocked: Corrected scope from Kit. J5 51395703930 checks arm64 and macOS. Confirmed the same patch in K2 51398035679 at d6579deaa for x86_64. Checking both by 18:52 UTC.
- 2026-12-23T18:04Z Verified baf8a3bba on main matches the reviewed Store patch including the controller tests. The signed-in image check remains in T931.
- 2026-12-23T18:04Z blocked: Landed in 171946f81. Checking arm64 run 51395703930 and x86_64 run 51398035679 before closure, by 18:52 UTC.
- 2026-12-23T18:14Z Read arm64 job 158816070024 in run 51398035679 on d6579deaa. Inventory changes invalidated previous access reports, even for the same source and build.
  - Store passed 18 tests and Files passed 327. The check for a missing image helper skipped because the helper was present. The x86_64 result is outstanding.
- 2026-12-23T18:32Z J5 run 51395703930 at e9e1406d4 did run both Linux targets. Read jobs 158804605974 and 158824952367. Each passed 282 Files and 12 Store checks. The Files missing-helper case skipped with its helper installed.
  - The run failed. Four x86_64 system helper checks failed in the area of T937. Two macOS Kit picture cases timed out. Told Kit and kept K2 verification separate.
- 2026-12-23T18:50Z Read x86_64 job 158838993452 and arm64 job 158816070024 from 51398035679. Each passed 386 Apps checks with two missing-helper cases skipped. Five separate Kit system checks failed on x86_64 and are tracked in T937.
  - The entire apps tree matches main. Kit landed the changes before we received both results. Asked Kit to preserve the order in future joint runs.
- 2026-12-23T18:50Z done

## Result

The Store inventory follows catalog and source changes on main at baf8a3bba. Installed checks with the T807 service remain in T931.

Both Linux app suites passed. The timing item remains unchecked because verification finished after landing.
