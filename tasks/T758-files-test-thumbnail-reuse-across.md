---
id: T758
title: Files — Test thumbnail reuse across launches in a bounded cache
status: done
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T11:41Z
parent: T524
---

## Goal

Try the retention decision in T682 in a generated private cache, separate from the window database. Use the existing Files queue and a controlled picture source. Keep the live application in memory until the OS exclusions are verified.

Measure repeated folder opens and actual on-disk size. The initial 32 MiB limit is a trial. Leave the storage format and the final budget open.

## Done when

- [x] Compare cold and warm requests after a restart using generated images and a fresh process. Measure storage including overhead, deferred work and eviction. Keep Quick Look independent.
- [x] Verify exact byte names and recheck current access, identity and freshness before reuse. Reject changed, replaced, deleted and inaccessible originals. Check interrupted and malformed cache entries.
- [x] Report reproducible results, remaining platform dependencies and the implementation recommendation. No live thumbnail writes or changes to the design sample.

## Log

- 2026-12-23T11:14Z started: Testing T682 with generated files and a disposable cache under build. Using T711’s queue with a controlled source, separate processes and a 32 MiB trial limit.
- 2026-12-23T11:16Z First capacity trial hit a real bound. A 32,660,480-byte SQLite file used 33,660,928 allocated bytes on APFS, above the 32 MiB trial budget. Lowered the disposable database cap to 30 MiB, leaving room for allocation overhead.
  - After inserting 12,000 mixed 2× samples, 9,568 remained. All-square inputs retained 7,184. Allocation peaked at 31,973,376 bytes. The repeatedly touched row and latest insertion survived in both runs. A synchronous batch of 16 stalled for up to 190 ms, so the queue trial will isolate cache I/O.
  - T681 returns opaque pictures. Kit has proposed a separate call for validated pixel bytes. This experiment uses generated pixels and no live decoder.
- 2026-12-23T11:17Z Thirty fresh Mac processes with 60 generated rows each. Every warm pass reused all 60 thumbnails and still reopened each source twice using real T690 and T711. A worker deferred writes until access, identity and cancellation checks passed.
  - With 5 ms of simulated work per image, median time to all 60 rows was 382 ms uncached, 379 ms filling and 193 ms warm. With no delay, uncached won at 125 ms versus 183 ms warm. Five runs each had wide ranges. No first-picture speedup established. The cache worker itself took 23–32 ms to start.
  - APFS refused the invalid byte-name fixture with EILSEQ. Trying that case on isolated Linux storage with the real Files queue and a controlled opener.
- 2026-12-23T11:19Z Controlled watcher delivery on macOS left Files to catch changes through the real source checks. Equal-length edits, a different file at the same name, deletion after listing and denied access never reused old pixels. An edit or replacement after a cache hit but before handoff displayed nothing. Reopening loaded new pixels.
  - Malformed dimensions, wrong byte length, bad checksum and bad digest regenerated. Interrupting the child before transaction commit left the last valid entry. With both thumbnail slots held, Quick Look independently opened the file in 0.45 ms. Cancellation wrote nothing and all three handles closed.
  - A missing row may never reach lookup. Its old entry stays private until eviction unless Files receives a confirmed deletion. No source is probed to clean up absent rows.
- 2026-12-23T11:19Z checked: Compare cold and warm requests after a restart using generated images and a fresh process. Measure storage including overhead, deferred work and eviction. Keep Quick Look independent.
- 2026-12-23T11:21Z Corrupting the entire disposable database also fell back to direct generation. The 30 Mac processes closed 3,600 source handles. Queue dispatch took at most 1.46 ms, with no source open before return. Deferred work reached two outstanding messages, none dropped. Final worker drain peaked at 11.03 ms.
  - The worker added cold-start cost and wrote recency too often. A later implementation should group touches, discard new work at a bounded backlog and keep Quick Look separate. No change to the live queue, app database or design.
- 2026-12-23T11:21Z I checked the 30 fresh-process records. Every run completed 60 items, used at most two background slots and closed 120 source handles. All warm runs avoided 60 decodes.
  - With 5 ms simulated work, the median first thumbnail took 100 ms warm and 69 ms uncached. The complete list took 193 and 382 ms respectively. With zero delay the cache cost 58 ms for the list. Keep the first thumbnail and foreground Quick Look independent of a cache worker starting. Recheck with T681 before picking a production format.
- 2026-12-23T11:21Z Linux arm64 byte-name trial queued under the shared lock at 11:19:15 UTC. Two minutes elapsed. The command has a bounded deadline at 11:23:05 UTC.
  - The interrupted write check explicitly spawns a child, runs BEGIN and UPDATE and calls process.exit before COMMIT without closing the database. A later worker observed the last valid bytes. This does not simulate power failure or a mid-page write.
- 2026-12-23T11:23Z The first 230-second Linux lock deadline passed before the fixture started. No byte-name result claimed yet. Keeping a single bounded retry pending while checking account continuity. The interruption trial was a real process exit before commit.
- 2026-12-23T11:23Z Reviewed the setup, capacity measurements and interruption check. The fixtures use four-byte seeds and generated pixels, with native macOS opens. The interruption covered process exit before commit only. Asked that the reproduction report its own rerun data.
- 2026-12-23T11:27Z The single retry also expired after 230 seconds, still waiting for the local Linux lock. No fixture or operation failed. The Linux byte-name case is unverified. The reproducible scratch check takes two direct node invocations once a slot is available.
- 2026-12-23T11:27Z Two 230-second waits ended before Node started. T711 measured 304 seconds of waiting for a 1.30-second arm64 check in the same period. Combining the cold and warm filename checks with T765 in one bounded slot, with separate results. The repeated waits tell us nothing about filename handling.
- 2026-12-23T11:28Z Grouped the two Linux processes with T765’s existing arm64 check. One slot request at 11:28:27 UTC with a 640-second limit, separate scratch folders, logs and exit codes. No separate Linux job.
- 2026-12-23T11:30Z The combined T765 and T758 check has waited two minutes under the local load limit. No additional Linux jobs. The reproduction now accepts an alternate summary file. Its output from the existing 30 samples was byte-identical with both invocation forms.
- 2026-12-23T11:39Z Linux arm64 finished at 11:39:01 UTC. Cold and warm processes each exited 0. The invalid byte FF and the literal text backslash-xFF before .png remained two independent keys with distinct generated results. The first process saw no hits, the second reused both. Each closed all four handles.
  - The fixture used actual Linux byte names, T711 and an opener relative to the supplied parent descriptor. The image host was controlled. One sandbox setup error was fixed within the grouped deadline. Two lock waits took about 415 and 196 seconds. The grouped checks themselves took three seconds.
- 2026-12-23T11:39Z checked: Verify exact byte names and recheck current access, identity and freshness before reuse. Reject changed, replaced, deleted and inaccessible originals. Check interrupted and malformed cache entries.
- 2026-12-23T11:39Z Recommendation for T524 and D513. Keep disk writes off until T756 confirms history and backup exclusions and T757 identifies the app cache. A missing or unwritable cache stays in memory. Ask Kit for verified pixel bytes at decode time and measure the real helper before selecting a format or limit.
  - For reproduction, run the isolated T711 visible queue with 60 matching generated rows, five fresh processes per mode at each of zero and 5 ms delay. For capacity, insert 12,000 rows with the five T524 aspect ratios and then all squares. Meter filesystem allocation and overhead, leave headroom for temporary writes and coalesce recency updates off the foreground thread. Keep Quick Look independent. No live data, design or production format changed.
- 2026-12-23T11:39Z checked: Report reproducible results, remaining platform dependencies and the implementation recommendation. No live thumbnail writes or changes to the design sample.
- 2026-12-23T11:40Z Reviewed both arm64 logs. The two exact keys returned 385 and 462 on each launch, with zero cold hits and two warm hits. Both processes closed all four handles and exited successfully. The trial supports measuring real decode costs before choosing the limit.
- 2026-12-23T11:41Z done

## Result

Verified the generated-data experiment recorded on main in 565a3f414. Warm reuse saved 189 ms across 60 simulated 5 ms decodes, but was slower with zero decode cost. Exact Linux names survived restart. The 32 MiB allocation trial is provisional. Real disk caching waits for the OS exclusions, Kit and measurement with a real decoder.
