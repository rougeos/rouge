---
id: T2123
title: Files — Fill visible List details when a tall window returns
status: done
owner: apps-coordinator
area: apps
created: 2026-12-27
updated: 2026-12-27T18:48Z
parent: T2118
---

## Goal

Kit pointed out that a restored 1,000 pt window shows more than the 24 rows prepared in T2118. Check the first visible labels against the saved window height and the actual row height.

Use a bounded number of requests with one overall 16 ms wait. Use the existing range events after mount. Keep the 100 ms busy indication and the verified visit handoff. Leave the default window and the native frame assertion intact.

## Done when

- [x] Compare a default, tall and very tall restore. Check descending order, the work bound, a delayed second batch and cancellation. Measure the change on a large generated list.
- [x] Verify the reviewed change against the shared cache and full Linux checks. Record which visible rows remain outside the bound.

## Log

- 2026-12-27T16:03Z started: Tracing the saved size and the opening metadata wait on the combined T2076 and T2118 Files tree.
- 2026-12-27T16:05Z The regular Kit row and the native Files check both use 24 pt. Files already keeps a resize received while the folder loads.
  - The shared cache groups requests in batches of 24, so one opening timer can cover every batch. Keep 24 requests through 600 pt and estimate taller windows from the full height, rounded up and capped at 64.
- 2026-12-27T16:07Z In the private merged tree, the focused restore check failed against the previous implementation and passed with the height estimate.
  - It saves real window rows in memory and supplies immediate details, so disk timing does not decide this check. The first descending records contain 24, 42 and 64 labels at heights of 600, 1,000 and 2,200 pt.
- 2026-12-27T16:08Z I reviewed the saved and pending resize paths. On the branch with T2121 the tall-window candidate passed strict Files types and all 45 focused checks, including List, reading and launches. Shared cache measurements follow.
- 2026-12-27T16:09Z With 1,000 generated entries, all ten warm 1,000 pt restores sent all 38 sampled rows on the first update, up from 24. Median time from open to first host records was 15.61 ms versus 13.02 ms.
  - All ten default samples held at 24 reads. With an 88-row range at 2,200 pt, rows 65 through 88 filled on the range event. The range and the Kit host were simulated.
  - A held 25th lookup left the first 24 labels in place. A controlled clock confirmed one 16 ms deadline across the batches and the 100 ms busy mark. An immediate close raced unmount and allowed another lookup. Releasing after the subscriptions ended held at 25 in both repeats.
- 2026-12-27T16:09Z Sent signed c0fe8aef9 on kit/t2118-list-open to Kit for build 43 after 2f0bb6f4e and 8cb69e828. Verified the exact merge with 242d1c2ee. Strict Files types and 70 focused checks passed with no skips, including the delay, handoff and thumbnail checks. The native first-frame assertion is unchanged.
- 2026-12-27T16:09Z Five immediate close repeats started 26, 27, 26, 26 and 26 lookups by the final release, from 25 at Close. One in-flight read finished afterward each time. There were no new lookups or late record updates in the following 115 ms.
  - The launch harness passed a saved descending restore, a fresh early resize, a resize during restore and cancellation while lookup 25 waited. The first criterion is covered headlessly. Linux frame evidence remains with the combined run.
- 2026-12-27T16:09Z checked: Compare a default, tall and very tall restore. Check descending order, the work bound, a delayed second batch and cancellation. Measure the change on a large generated list.
- 2026-12-27T16:09Z assigned: apps-coordinator
- 2026-12-27T16:09Z I checked five immediate closes. Between the close request and the table detaching, one or two further lookups started. One completed afterward. No new lookups started after detaching and no late records appeared. At 2,200 pt, rows 65 through 88 populated through the regular viewport callback.
- 2026-12-27T16:09Z blocked: Kit build 43 will check both Linux targets. Check the tall window from an installed build too. The first 64 rows are the upper bound before measuring the viewport.
- 2026-12-27T16:10Z The patch applies to the merged tree. All 51 targeted checks passed, along with the private deadline, handoff, launch and close probes. The Apps coordinator has the patch, measurements and replay.
- 2026-12-27T16:11Z The handed-off patch matches c0fe8aef9 with T2076. Six more row-order checks passed on that combination, bringing the focused replay to 76 passed, none skipped. At 1,000 pt the median warm time to first host records rose by 2.59 ms. The native frame measurement is still outstanding.
- 2026-12-27T16:16Z Kit reviewed the height estimate and the shared deadline and accepted c0fe8aef9 for build 43. The check includes the first row beyond the estimate.
- 2026-12-27T18:48Z unblocked
- 2026-12-27T18:48Z The height estimate in 1478879f1 on main matches the reviewed source. Both Linux unit and window suites passed in 52149312574. The native trace covered 22 rows. The very tall case is headless.
  - At 2,200 pt, labels 65 through 88 arrived on the viewport callback. T1133 retains the installed checks, including a tall restore.
- 2026-12-27T18:48Z checked: Verify the reviewed change against the shared cache and full Linux checks. Record which visible rows remain outside the bound.
- 2026-12-27T18:48Z done

## Result

Files uses the saved height to prepare up to 64 rows within the same 16 ms. The tall restore case now supplies all 38 sampled rows at 1,000 pt. Larger viewports request the rest when measured.
Landed as 1478879f1. Both Linux suites passed. The installed window remains in T1133.
