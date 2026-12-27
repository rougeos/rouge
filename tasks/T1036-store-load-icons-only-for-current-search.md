---
id: T1036
title: Store — Load icons only for current search results and the open app
status: done
owner: Store inventory agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:18Z
parent: T508
---

## Goal

T1033 measured real local icons. Turn the scheduling and cancellation behavior into a Store controller using the eligible T1028 listings. Make the first usable result available while later reads continue.

Use only the local variants supplied by the current catalog. Keep the reader replaceable until installation and delivery are settled. Keep the visual review, catalog packaging and persistent storage separate.

## Done when

- [x] Read only visible listings. Limit concurrent result reads to two through cancellation and rapid changes. Reuse unchanged work and release obsolete answers exactly once. Exercise the preferred app page size and a missing variant.
- [x] Check the first render after changing the query, inventory and selected offer, including a late answer and a return to a previous choice. Exercise the controller against the direct PNG trial and run Store checks on both Linux targets before landing.

## Log

- 2026-12-23T20:50Z started
- 2026-12-23T20:51Z Started at ed937edfb. Reusing the T1028 listing object for a visible row and the exact Look report for a page. The injected local read gets an eligible variant and a cancellation signal. Keep the two slots occupied until canceled reads actually settle.
- 2026-12-23T20:53Z Store type check, Kit controller structure and 34 Store tests pass on Linux arm64. Covered StrictMode mount, reused overlapping rows, page fallback on its own branch, inventory and offer replacement on the first render, stale answers, unmount and drain before reuse. Running the direct PNG handoff next.
- 2026-12-23T20:54Z checked: Read only visible listings. Limit concurrent result reads to two through cancellation and rapid changes. Reuse unchanged work and release obsolete answers exactly once. Exercise the preferred app page size and a missing variant.
- 2026-12-23T20:54Z Verified the exact source hashes in the guest after a transient short read. All 35 Store tests, controller structure, scoped types and diff checks pass on arm64. Direct Linux PNG handoff through the new controller showed the first of 24 in 13.55 ms, last in 133.20 ms in one run. Both page sizes worked.
  - Two live reads at most. Four cancellations, 54 of 54 direct helpers and files closed, 50 of 50 native images released, 22 descriptors before and after. No packaged launch or screen timing. Review patch 79dedd006043 on ed937edfb. Both joint Linux targets remain before landing.
- 2026-12-23T20:54Z blocked: Waiting for Apps review before signing and combined checks on both Linux targets.
- 2026-12-23T20:55Z Signed local commit 1074dbeae1d18d920b72e9ca2b8820d2eac4991a on kit/t1036-store-icons. Verified the SSH signature against the previously verified T1028 key, parent ed937edfb and identical reviewed three-file diff 79dedd006043 before and after signing. Clean worktree, no push. Arm64 types, 35 Store tests, controller structure and direct PNG handoff passed on this patch.
- 2026-12-23T20:55Z blocked: Waiting for the combined Kit workflow on both Linux targets and Apps review before landing.
- 2026-12-23T20:55Z Reviewed the three files at 1074dbeae, checked the signature and reproduced the patch hash 79dedd006043 on ed937edfb. Confirmed the concurrency assertion runs outside the reader and the PNG trial released every image. Sent to Kit for combined verification.
- 2026-12-23T21:04Z Combined at 294774f4b. Reapplied 1074dbeae and T1038 over the T663 tree in a private index and checked all app paths against 2307dd7cf. No differences. Both architecture results remain.
- 2026-12-23T23:18Z On main in a9b808663. The Apps tree at b93445ce6 matches d04917fda from Kit run 51450202634. Verified 40 Store tests passed on each Linux target in jobs 158994356154 and 159013598321.
- 2026-12-23T23:18Z checked: Check the first render after changing the query, inventory and selected offer, including a late answer and a return to a previous choice. Exercise the controller against the direct PNG trial and run Store checks on both Linux targets before landing.
- 2026-12-23T23:18Z done

## Result

Store requests icons for visible results and the current offer. Late reads cannot put old icons back after a refresh. The local reader trial used generated images.
