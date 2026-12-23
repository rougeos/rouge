---
id: T1106
title: Store — Sort only new listings when another catalog becomes available
status: in-progress
owner: Apps delivery agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:41Z
blocked: Awaiting Apps review of the patch, including the noisy preordered results, before signing and joint checks.
parent: T508
---

## Goal

T1104 measured 209 ms of cumulative preparation with eight generated catalogs and 107 ms with an incremental merge. Reuse display order inside one live catalog read. Preserve the first source behavior, query ranking, source order for ties, exact listing identities and retirement on replacement.

Keep the prior order private to this read. Avoid storing extra snapshots, keeping a cache across reads or adding an unchecked ordering argument to prepareSearch.

## Done when

- [x] Compare each published display order and text query with a complete preparation. Include out-of-order completion, ties, failed and empty sources, replacements and late responses. Verify that an earlier search result keeps its original order.
- [ ] Repeat the multi-source measurement, check the one-source path and review memory. Run Store tests, scoped types and structure checks, then review the patch.
- [ ] Verify with Kit on arm64 and x86_64 and land the signed change on main. Keep the live catalog reader and page in their existing tasks.

## Log

- 2026-12-23T23:25Z started
- 2026-12-23T23:26Z Working on fc6e7c3a5. Keeping prepareSearch unchanged for full preparation. The progressive reader will own its prior order and retire it with the existing catalog read. No new cache or caller-provided ordering.
- 2026-12-23T23:28Z The patch keeps the previous display order in one reader closure and receives only completed catalogs. Stable equal names take List order. A new test holds earlier search objects and rechecks each listing by reference after later successes, an empty catalog and a failure. The first scoped type and lifecycle checks passed. The guest is much slower than the earlier comparison, so timings will use alternating pairs with reported limits.
- 2026-12-23T23:29Z checked: Compare each published display order and text query with a complete preparation. Include out-of-order completion, ties, failed and empty sources, replacements and late responses. Verify that an earlier search result keeps its original order.
- 2026-12-23T23:30Z All 41 focused Store tests, scoped types, structure and 72 lifecycle comparisons per variant passed. Both full and merged versions retained 18928 and 21632 row references in the last two orders and the weak samples were gone after exit. The focused test command took 9.46 seconds on this busy guest, compared with 0.15 seconds during T1104.
- 2026-12-23T23:31Z The first latency pass hit its 95-second timeout during timed repetitions after the reference checks. The guest showed large pauses throughout. Excluding that incomplete run, retrying the same inputs with four balanced pairs per case and a 200-second limit. Timings are for the paired comparison only.
- 2026-12-23T23:32Z Four balanced pairs finished for both ordinary and preordered data. In the ordinary eight-source case the last publication median fell from 339 to 174 ms, with large scheduling pauses, and the one-source case was 17.5 versus 17.9 ms. Checking comparison counts independently of host timing and separate retained memory.
- 2026-12-23T23:33Z The direct comparator probe counted 27339 calls in both versions with one source and 1214474 full versus 313381 merged at eight normal sources. This is independent of machine pauses. The preordered measurements printed but the shell encountered a parsing error after a scratch runner edit during execution. Repeating that case using the stable runner.
- 2026-12-23T23:35Z Four forced-GC pairs at 21632 entries measured about 18875 KiB full versus 18891 KiB merged incremental heap while mounted, 8 versus 9 KiB after exit. Across eight preordered sources, compare calls fell from 335271 to 116251. Separate wall timing remains noisy on this guest.
- 2026-12-23T23:37Z Preordered replay passed correctness but timing moved opposite T1104. At eight large sources the cumulative full and merged medians were 703 and 1257 ms. Merged won only one of four pairs. The ordinary case won three of four at 1097 and 638 ms. Even one preordered source with equal comparison counts spiked to 163 and 305 ms.
  - The measured comparison count reduction is repeatable. Recheck wall time on a quieter runner before claiming a gain on sorted inputs. Submitted three files for Apps review with no signature or push.
- 2026-12-23T23:37Z blocked: Awaiting Apps review of the patch, including the noisy preordered results, before signing and joint checks.
- 2026-12-23T23:40Z started
- 2026-12-23T23:40Z Apps review hit the shared lock limit. Preparing a separate, bounded trial using main-thread CPU and elapsed time around each reader fulfillment to commit, comparing ordinary and preordered input. Starting with a short validation and avoiding sustained contention on this guest.
- 2026-12-23T23:41Z Apps waited two minutes for the busy local test lock on the first attempt. The next independent replay passed all 41 Store checks, types, structure and 72 ordering and lifecycle comparisons per variant. It matched the reported comparison counts exactly. Asked for paired CPU time because the preordered input was slower by elapsed time despite fewer comparisons.
