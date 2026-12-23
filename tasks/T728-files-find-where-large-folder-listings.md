---
id: T728
title: Files — Find where large folder listings spend time before the first rows
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:47Z
parent: T717
---

## Goal

T717 measured a median extra 241 ms to open 12,000 entries on a busy shared machine. Separate directory reads, state work, filtering, sorting, indexing and table preparation before changing scheduling.

Use the earlier paired approach with generated folders. Keep timing code in a disposable build and compare with the unchanged app. Report how much time the probe itself adds.

## Done when

- [x] Measure small and large folders on the same host and distinguish CPU work from scheduling delays and waiting for I/O.
- [x] Preserve first-frame correctness in initial opens, live changes and reopens. Include timer delays and limitations of the measurements.
- [x] Recommend a first small change based on the timing breakdown or report what prevented isolation. Keep any production optimization on a separate task.

## Log

- 2026-12-23T10:37Z started
- 2026-12-23T10:37Z Preparing an untracked measurement copy of T703 using its unchanged bundle as a paired control. Will instrument directory access, controller and database work, sorting, indexing and table records in the extra bundle only. Reuse the exact installed native host.
- 2026-12-23T10:39Z Submitted one arm64 run under the shared lock. It builds only the instrumented JS bundle and uses the matched T703 host. Eight sets alternate the unchanged and measured bundles, each on 2 and 12,000 entries, with the pilot excluded. Will compare wall time and thread CPU inside each phase.
- 2026-12-23T10:42Z After a 137s queue the excluded pilot drew the unchanged control. An instrument name collided with the shutdown callback in the extra bundle, preventing presentation in the measured variant. Discarded that pilot and used a distinct import name throughout. Submitted a fresh trial at 10:41:57 UTC.
- 2026-12-23T10:43Z The corrected pilot completed all 12 stage samples with the right first rows. The control bundle SHA-256 matches T703. The probe captured worker CPU, timer delays and multiple table record passes. The eight paired sets are running. Keeping T730 changes outside this baseline.
- 2026-12-23T10:44Z Eight interleaved sets completed in a locked private Linux arm64 Sway session after 21s queue and setup. Identical T703 host and renderer. Verified the unchanged control bundle hash. Each small and large folder was opened cold, renamed while open and reopened after a second rename in each variant.
  - 96 of 96 first confirmed presentations had the correct list and visible pair, with 65 null feedback times excluded. The first correct rows appeared on the first visible frame in both variants. Probe clock alignment and entry counts checked independently. Raw proof in build/worktrees/apps-t703-first/build/t728.
- 2026-12-23T10:44Z For 12,000 entries these are median phase wall time and worker thread CPU in ms. The asynchronous read includes queueing and conversion, plus any other work on that thread.
  - Cold read 6.55/2.63, cache entries 4.81/1.64, filter 0.64/0.46, sort 5.07/4.33, Files index 5.29/3.55, Table index 3.90/2.54 and Table records 36.34/23.96. Opening the database took 2.44 ms and saving the window 1.28 ms.
  - Live rename read 7.40/2.62, entries 4.14/3.04, sort 4.76/4.66, Files index 1.98/1.96, Table index 6.79/4.50 and records 6.51/5.48.
  - Before every reopen the watch had already read the folder in the closed interval. Reopen had no measured Work enumeration, sort 4.55/3.62 and Table records 32.34/20.84.
  - Recorded synchronous work at 2 versus 12,000 entries took 3.49 versus 59.92 ms cold, 0.20 versus 27.40 ms live, 1.09 versus 43.90 ms reopen. CPU on the large case was 39.26, 21.23 and 30.55 ms. Sub-ms CPU values are noisy. CPU excludes other threads. Wall time beyond it mixes scheduler delay, native work and waits.
- 2026-12-23T10:44Z checked: Measure small and large folders on the same host and distinguish CPU work from scheduling delays and waiting for I/O.
- 2026-12-23T10:44Z Median worst timer lateness on a nominal 5ms interval was 77 versus 275 ms cold, 4.5 versus 30 ms live and 28 versus 301 ms reopening the two and 12,000 entries. This includes scheduler and runtime delay on the instrumented thread.
  - Within paired sets, probe minus control receipt ms on small and large folders was +100 and −339 cold, +4.9 and −2.9 live, +84 and −96 reopening. Even whole-process CPU deltas changed sign under contention. No stable total instrumentation penalty can be inferred. Replaying the log work separately to bound the cost of recording itself.
  - Software rendering and cached generated files only. The control still had slower large views in all eight sets at all three stages. No absolute prediction for a physical desktop.
- 2026-12-23T10:44Z checked: Preserve first-frame correctness in initial opens, live changes and reopens. Include timer delays and limitations of the measurements.
- 2026-12-23T10:44Z Table record preparation repeated before receipt in all eight large cold trials, three passes in seven. Median cost of the extra passes was 8.6 ms elapsed and 8.5 ms thread CPU. Only one sort and one Files index build occurred per opening. The columns slice in Kit Table produces a fresh dependency for each records memo.
  - Recommend Kit measure preserving stable column references when inputs are unchanged, rechecking focus, selection and cursor semantics. Then time the path from record submission through first commit. From the end of the first records pass to feedback, the medians were 292 ms cold and 339 ms reopening. That includes repeat passes, scheduling, rendering and buffering. It cannot be attributed to sorting or to Kit alone. T730 separately measures sharing the order across readers.
- 2026-12-23T10:44Z checked: Recommend a first small change based on the timing breakdown or report what prevented isolation. Keep any production optimization on a separate task.
- 2026-12-23T10:47Z Separate calibration replayed 1,909 records from 16 instrumented processes, one warm-up then ten rounds. Median cost per complete trace covering all three stages was 0.64 ms elapsed and 0.60 ms thread CPU for sampling, serialization and approximate tmpfs writes. This excludes timer interference, runtime compilation and scheduling. The paired receipt deltas still rule out a precise total overhead figure.
  - Recomputed all four summaries and rechecked the six original T703 hashes. The probe left the original bundle intact.
- 2026-12-23T10:47Z I reproduced the frame and Table summaries from all 96 observations. Kit took the follow-up in T734. The extra 8.5 ms of thread CPU is a median per large cold start, counting all passes after the first together.
- 2026-12-23T10:47Z done

## Result

Every confirmed first frame showed the expected rows. For 12,000 entries, median cold sort time was 5.07 ms. Preparing Table records took 36.34 ms and happened more than once in all eight large cold starts.

Kit is measuring the remaining delay in T734. These measurements used software rendering under load. The network, a physical screen and absolute time on the target device were outside this trial.
