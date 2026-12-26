---
id: T717
title: Apps weekly performance review — Files responsiveness and time spent waiting for builds
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T10:33Z
parent: T118
---

## Goal

Measure the cost of opening and updating a folder and the time a change spends waiting for a build or test. Start with the existing first frame trials and the recent Files and Preview checks.

Separate actual run time from queue time and first frame from correct content. Keep the review independent of the current designs.

## Done when

- [x] Report representative build, test and queue times with sample sizes. Identify redundant work or unnecessary waits and what might reduce them.
- [x] Measure Files on a generated large directory and after a local change, compare against existing first frame evidence and name the limits of each measurement.
- [x] Rank changes by measured impact and identify a first small experiment. Record any follow-up work separately.

## Log

- 2026-12-23T10:20Z started
- 2026-12-23T10:20Z The current Files tree at cdc9a1f75 matches T703 exactly at 470b2b7af. Reusing its verified production bundle and matched Linux Kit host. Comparing a two-file folder and a generated 12,000-file folder, including a rename while open and another during a windowless interval.
- 2026-12-23T10:24Z Build and check costs from existing logs, including queue delay where both timestamps exist.
  - One T635 Linux job waited 28m31s, then ran 38s including 98ms for three native checks. One T703 local production module build began within a second, took 7m20s for Cargo and 7m36s including setup and input helper. Its clean offline installation and bundle took 13s including 638ms bundling.
  - Four local arm64 Files runs took 6.80, 7.30, 7.41 and 9.49s of Node time on T706, T713, T715 and T711. Those cover different combinations of 55–95 tests with 0–4 skips. Preview T710 ran nine checks in 515ms on Linux and 293ms on macOS.
  - T715 reused the exact T703 native module. The local queue and setup took about 10s for all 55 checks, under one second before 20 window checks that ran in 385ms. Reuse an exact match and group compatible native cases in a shared job. A slot can cost more than the checks themselves.
- 2026-12-23T10:24Z checked: Report representative build, test and queue times with sample sizes. Identify redundant work or unnecessary waits and what might reduce them.
- 2026-12-23T10:27Z The paired run remains queued after 2m45s for a shared local slot. Its pilot waited about 70s. Continuing the delegated reviews while the same call waits. No second job.
- 2026-12-23T10:29Z Queue reached five minutes at 10:29 UTC. No new job. The pilot has passed all six first presentations. Reviewing the other Files branches during the wait and checking the queue deadline at 10:35.
- 2026-12-23T10:30Z The slot and isolated session became available at 10:30:26 UTC, 367s after the 10:24:19 submission, including sandbox setup. The measured pairs are running.
- 2026-12-23T10:31Z 12 interleaved arm64 Linux pairs with 2 and 12,000 generated items. The first confirmed presentation showed the list and both exact changed names on all 24 cold opens, 24 live renames and 24 reopens. No visible gap to correct rows. Excluded 48 null presentation times.
  - CLI or rename to receipt of correct feedback, median and maximum ms for 2 versus 12,000 entries
  - Cold 382/1531 versus 678/3115. Paired difference +241 ms, larger slower 10 of 12.
  - Live rename 25/64 versus 72/257. Paired difference +43 ms, larger slower 12 of 12.
  - Windowless reopen after a 250 ms pause 192/621 versus 417/2912. Paired difference +233 ms, larger slower 11 of 12.
  - T703 Work had 136 ms cold and 74 ms reopen medians for two files, also correct on the first frame. This run was busier even on two files. Use the paired comparison, without attributing the difference from T703 to code. CPU rendering, private Sway, cached tmpfs, no thumbnails. Receipt includes scheduling, buffering and polling. Only top rows inspected.
- 2026-12-23T10:31Z checked: Measure Files on a generated large directory and after a local change, compare against existing first frame evidence and name the limits of each measurement.
- 2026-12-23T10:31Z Ranked opportunities from the reviewed cases
  - 1. Queueing. The single T635 remote wait of 28m31s and this local 367s wait exceed many checks combined. Batch compatible native checks, continue focused local work while waiting and record submitted, started and ended times separately.
  - 2. Compiling a mismatched module took 7m20s in T703. Validate exact inputs for reuse before joining a queue, as T715 did. Keep the shared lock for every local Linux run.
  - 3. Files preparation. On cold open the median interval between the held frame and the first correct keys rose from 217 to 524 ms. The recorded keys to presentation interval was only 5 to 9 ms. A live rename was consistently slower on the large folder. T659 found yielding during sort slowed total work and the worst paired request.
  - First small experiment for a separate task. Repeat paired conditions with a timing breakdown of directory read, sort and index, Files state and row preparation to first keys. Keep row correctness and measure timer delay before changing scheduling. Raw records, recipe and summaries in build/worktrees/apps-t703-first/build/t717.
- 2026-12-23T10:31Z checked: Rank changes by measured impact and identify a first small experiment. Record any follow-up work separately.
- 2026-12-23T10:33Z Recomputed the paired results from all 72 raw records and compared the expected filenames to each first confirmed frame. The median extra time for the large folder was 241 ms on cold open, 43 ms for a live rename and 233 ms on reopen. T728 will measure the work before the first rows.
  - Continue batching compatible checks and reusing matching native modules. T715 and T716 share a hosted run. The T717 local run spent 367 seconds in the queue and setup.
- 2026-12-23T10:33Z done

## Result

Every first confirmed frame contained the expected visible names in the headless arm64 trial. Large folders added measurable delay before those rows. T728 follows that cost. Build waits outweighed many test runs, so the team is grouping compatible checks and reusing verified modules.
