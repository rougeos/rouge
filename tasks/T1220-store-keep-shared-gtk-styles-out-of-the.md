---
id: T1220
title: Store — Keep shared GTK styles out of the app permission summary
status: done
owner: Store access agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:14Z
parent: T508
---

## Goal

The service now includes two system appearance files among the grants for many apps. The App Store needs to omit those defaults when summarizing access while keeping the full report for inspection and comparison. T1197 identified the two exact cases.

Prepare the offered and installed data in the existing Store controller. Keep the T508 design review separate. Do not change what the OS grants or what the Kit reader returns.

## Done when

- [x] Check the two unconditional read-only image grants. Preserve explicit requests, unknown conditions, grants from other sources, broader access and refusals. An unavailable report must remain different from a confirmed empty list.
- [x] Compare the offered build and installation separately. Keep the original replies and T931 counts unchanged. Check the controller with both Linux targets before landing.

## Log

- 2026-12-24T04:20Z started
- 2026-12-24T04:20Z Apply the distinction from T1197 to both reports in useAppAccess on kit/t1220-access, starting at 1c040cbc1. The recorded OS responses are on main at 19d5c1992. Keep the Kit protocol, the detailed data and the T508 preview unchanged.
- 2026-12-24T04:21Z The two merged defaults are image grants for xdg-config/gtk-3.0/gtk.css and xdg-config/gtk-4.0/gtk.css with asked false, read level and no conditions. Both report kinds already pass through useReport. I will add a separate summary list there and retain each complete Kit reply for details and counts.
- 2026-12-24T04:23Z Added summaryGrants to both successful report types. The complete Kit grants and refusals still drive hasRequests and raw counts. An unavailable report leaves the summary undefined. A confirmed report may have an empty summary.
  - The new check failed on the original controller. All 45 Store tests, scoped TypeScript and controller structure passed on the patch. Ten recorded and 24 generated reports passed with the merged OS records at 19d5c1992.
- 2026-12-24T04:23Z checked: Check the two unconditional read-only image grants. Preserve explicit requests, unknown conditions, grants from other sources, broader access and refusals. An unavailable report must remain different from a confirmed empty list.
- 2026-12-24T04:23Z The rebuilt T931 probe passed all 32 private socket cases with 31 List, 23 Access and no other calls. Raw grant and refusal counts remain 3 and 1 for the ordinary example and 6 and 0 with an account grant. The complete T1197 and T931 output matched the prior run byte for byte.
  - The two-file patch and replay instructions are in build/t1220. No live service or design checks. Both Linux targets remain pending.
- 2026-12-24T04:23Z blocked: Awaiting Apps review of the two-file patch and joint Kit verification on both Linux targets.
- 2026-12-24T04:24Z unblocked
- 2026-12-24T04:24Z Coordinator replayed the failing original and all 45 passing controller tests. Scoped types and app structure passed. The ten recorded and 24 generated examples retained the original details. The rebuilt T931 probe passed 32 cases with only List and Access calls.
  - Signed 2596f1310 after T1216 on kit/t1220-access. This prepares data for T508 and leaves the review canvas unchanged.
- 2026-12-24T04:24Z blocked: Awaiting both Linux targets in the next shared Kit run and landing. T1142 covers installed service verification.
- 2026-12-24T04:28Z The combined Linux arm64 run with T1222 passed all 45 Store and 529 applicable Files checks. Only the missing-helper check skipped because that helper was present.
- 2026-12-24T08:14Z I checked the reviewed code against 39eec92f5 and the landing at 6dd6c9db3. Run 51534947132 passed 656 app tests and 65 Files window checks on each Linux target. Two decoder-absence cases skipped on each.
  - Kit merged after arm64 passed. The x86_64 result came after the merge. I verified it before closing this task. T1246 records the job details.
- 2026-12-24T08:14Z checked: Compare the offered build and installation separately. Keep the original replies and T931 counts unchanged. Check the controller with both Linux targets before landing.
- 2026-12-24T08:14Z done

## Result

The Store omits the two implicit read-only style grants and preserves explicitly requested access. The original service replies are unchanged.
