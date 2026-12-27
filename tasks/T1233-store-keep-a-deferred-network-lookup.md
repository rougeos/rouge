---
id: T1233
title: Store — Keep a deferred network lookup tied to the page that requested it
status: done
owner: Store inventory agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:14Z
parent: T508
---

## Goal

After a catalog refresh the Store defers a network lookup until the person asks again. Check what a retained Reload action from an earlier page or inventory does once the selection or the source changes.

Use the real controllers with generated service replies and no external catalog access. Keep retries of an unsuccessful local List possible.

## Done when

- [x] Record the sequence of List, Access, Look and Refresh calls after a page or source changes and after a same-page refresh. Check actions retained during loading, failure and unmount.
- [x] If an obsolete action can begin a new network request for the wrong page or after the person’s choice changed, prepare a focused fix and regression cases for Apps review. Verify ordinary intentional retries and source switches.

## Log

- 2026-12-24T04:50Z started
- 2026-12-24T04:52Z Reproduced with the real inventory and access controllers and generated Kit reports. After Refresh ended with only List and Access, a saved earlier Reload sent List, Look and Access. An older action also issued Look for a different app or a different source. No external catalog or live service was used.
- 2026-12-24T04:53Z The scratch patch ties Reload to the committed app, source, offer build and List. The original 45 tests passed on the earlier code and all three new cases failed there. All 48 passed with the patch, including the same-object A to B to A visit, a double press and the current failed-list retry. Store types and controller checks passed.
  - Across 15 generated traces, 11 obsolete actions now add no calls. A current failure retry, a current replacement while loading and a current equivalent page still send one List, Look and Access. Unmount sent none on either version. No public API changed.
- 2026-12-24T04:53Z Verified the two-file review.patch applies and matches the tested files on b9d9fdca1. See build/t1233/README.md for replay, exact service traces and limits. The service boundary received a network-backed Look descriptor in the original cases. Delivery and answers were simulated, with no real network access.
- 2026-12-24T04:53Z checked: Record the sequence of List, Access, Look and Refresh calls after a page or source changes and after a same-page refresh. Check actions retained during loading, failure and unmount.
- 2026-12-24T04:53Z checked: If an obsolete action can begin a new network request for the wrong page or after the person’s choice changed, prepare a focused fix and regression cases for Apps review. Verify ordinary intentional retries and source switches.
- 2026-12-24T04:53Z blocked: Awaiting Apps review and replay of the two-file Store patch.
- 2026-12-24T04:54Z unblocked
- 2026-12-24T04:54Z Reproduced all three new failures on the previous controller. With the change, all 48 Store checks, scoped TypeScript and the controller structure check passed. The 11 obsolete actions made no calls. Fresh retries retained the selected source.
  - Compared both files with the tested copy before signing 36526bccb on top of b9d9fdca1. The handoff to Kit is for the next shared run. No installed or live service checks here.
- 2026-12-24T04:54Z blocked: Waiting for both shared Linux runs and landing after T1222. The current run on 02425fd8d does not contain this change.
- 2026-12-24T04:55Z 36526bccb read and taken into the next tree.
- 2026-12-24T04:56Z Kit accepted the correction in 3becc92a1. All Apps files on the next shared branch match 36526bccb, including the four preceding changes.
- 2026-12-24T08:14Z I checked the reviewed code against 39eec92f5 and the landing at 6dd6c9db3. Run 51534947132 passed 656 app tests and 65 Files window checks on each Linux target. Two decoder-absence cases skipped on each.
  - Kit merged after arm64 passed. The x86_64 result came after the merge. I verified it before closing this task. T1246 records the job details.
- 2026-12-24T08:14Z done

## Result

Changing pages retires an obsolete Store lookup. A deliberate retry on the current page still works.
