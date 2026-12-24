---
id: T1227
title: Files — Time folder requests queued behind a large directory
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:49Z
parent: T1214
---

## Goal

Kit waits 500 ms for the app to name a window. T1214 held a request artificially past that point. Measure the time to an actual Files answer when a small folder is requested just after a large folder.

Use generated data and the current reviewed Files launch code in scratch. Distinguish local opening, time in the queue and the answer. The native compositor and any change to its timeout remain with Kit.

## Done when

- [x] Compare single and paired requests to small and large directories before and after caching. Check the window and final folder, record counts and times and identify any artificial delays.
- [x] Report whether the fallback is reachable in the measured workload. Quantify the delay by stage, name the limiting step and keep a repeatable bounded case, without changing product behavior.

## Log

- 2026-12-24T04:38Z started
- 2026-12-24T04:39Z Using b9d9fdca1 with T1214’s recording host, real launch dispatch and mounted navigation. I will compare 12 and 12,000 generated entries against a larger case beyond the 20,000-entry idle cache limit. The harness will measure both the handler answer and the host request without holding a read or polling for a render.
- 2026-12-24T04:40Z The mounted pilot returned the expected live and saved window for all eight measured Opens. A first small request after 12,000 rows took 36.1 ms, including 33.6 ms in the queue. Its return took 1.0 ms without re-enumerating. Expanding to three trials per size and arrangement, including a folder above the idle cache budget.
- 2026-12-24T04:42Z Half-second threshold reached without holding a launch. In the production React test-renderer diagnostic a large reply took 547 ms. The paired small answer took 822 ms, including 547 ms waiting and 274 ms synchronously closing the previous directory watcher. The actual small readdir took 0.18 ms. This is a Mac controller measurement, not evidence of native focus or Linux behavior.
- 2026-12-24T04:42Z All 144 measured Opens selected the expected mounted browser and folder, with the final SQLite row and wire request checked. Both production-mode series crossed 500 ms as did the development series. Across 12,000-entry runs the slowest host answer took 47.84 ms. Their return visits needed no enumeration.
  - The 48,000-entry listing exceeds the idle cache limit. In the final three return pairs the small folder was cached at dispatch but evicted before the visit started. The largest delay was synchronous watch closure during eviction, in addition to time queued. The test host adds JS scheduling but no injected stalls or polling. No conclusion about Linux or native focus.
  - Replay and per-stage summaries are in build/t1227/README.md. Run bash build/t1227/run prod to repeat the diagnostic.
- 2026-12-24T04:42Z checked: Compare single and paired requests to small and large directories before and after caching. Check the window and final folder, record counts and times and identify any artificial delays.
- 2026-12-24T04:42Z checked: Report whether the fallback is reachable in the measured workload. Quantify the delay by stage, name the limiting step and keep a repeatable bounded case, without changing product behavior.
- 2026-12-24T04:42Z blocked: Awaiting Apps coordinator review of the mounted launch timing and Mac watcher costs.
- 2026-12-24T04:44Z unblocked
- 2026-12-24T04:44Z Coordinator replay hit 0 rather than 48,000 at the last recorded sort call. Preserving the original failed log and row assertion. I will trace which snapshots were prepared, committed and present when the request answered, with a separate event-order control outside the timing sample.
- 2026-12-24T04:44Z The coordinator recomputed all 144 timing records. One fresh production-mode run returned zero rows where 48,000 were expected. The earlier request spent 811 ms closing a watcher. Preserve the failed replay and identify which snapshot the assertion read before accepting the numbers.
- 2026-12-24T04:46Z A separate control delivered one delayed creation notification after preparation. The browser and path answered at 14.69 ms with the listing still stale. All 12,000 rows committed at 49.74 ms. The unchanged full-rows assertion failed in that control. The original Mac failure has no notification trace. A fresh live run showed creation notifications in two large requests and passed 48/48 with stronger checks at preparation, layout and answer. The Open contract allows Opening during refresh.
- 2026-12-24T04:47Z Preserved repeat.log and the negative control in inject.log. In a separate controlled Opening case, the intended browser answered at 9.45 ms while the prepared listing was stale. The host request followed at 42.88 ms and all 12,000 rows committed at 60.81 ms. The launch contract permits Opening. A reply by itself cannot establish that all rows are ready.
  - The updated runner reports this state separately and excludes it from complete timing samples. All 48 normal calls passed the stricter final replay with three above 500 ms. Both live traces and replay commands are in build/t1227/README.md. The original missed notification order cannot be proven.
- 2026-12-24T04:47Z blocked: Awaiting Apps coordinator review of the separate Opening outcome and strict replay.
- 2026-12-24T04:49Z unblocked
- 2026-12-24T04:49Z Repeated the controlled change notification. Files answered at 23.64 ms, the recording host received the browser at 118.11 ms while Opening was visible and all 12,000 entries appeared at 161.86 ms.
  - This is a valid intermediate state. The first unrelated live failure had no trace to confirm the same cause. The stricter live replay and T1231 each delivered complete row sets in 48 cases.
- 2026-12-24T04:49Z done

## Result

The small folder waited behind the larger request. On the Mac, synchronous watcher closure contributed 273.54 ms to the slowest 822.6 ms response, beyond Kit’s 500 ms wait. This did not reproduce in 48 Linux arm64 cases on a memory filesystem.

A controlled stale listing produced a correct browser response while the rows were still loading. The original untraced zero-row failure remains unexplained. The measurements exclude native focus and painting.
