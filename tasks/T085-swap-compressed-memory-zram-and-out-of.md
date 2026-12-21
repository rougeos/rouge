---
id: T085
title: Swap: compressed memory (zram) and out-of-memory handling, as the specs intend
status: done
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-18T05:47Z
---

## Goal

The image has no swap of any kind today (checked on the lab desktop, 2026-12-17: no swap device, no zram device, swappiness 60; zswap is switched on in the kernel but does nothing without a swap device; systemd-oomd runs but no group is set for it to watch).

The stated intent is compressed memory only (zram), with no swap on disk and no hibernation in v1 (spec 04, state table; spec 22).

Build that: a zram swap device set up at start, its size, compressor and the matching kernel settings chosen from measurements, zswap off when zram is on, and systemd-oomd told what to watch, so that a machine short of memory slows down and then ends the heaviest app, and never freezes.

Open points are Q162.

## Done when

- [x] A zram swap device exists after start on both architectures, checked by a test in every build
- [x] Size, compressor and kernel settings chosen, with the measurements behind them
- [x] Under memory pressure in a VM the machine stays responsive and the heaviest group is ended, not the session
- [x] Spec 04 and spec 24 say what was built

## Log

- 2026-12-17T21:58Z The owner decided on 2026-12-17 that swap on disk and hibernation are also needed (D165, task T086). This task is unchanged and goes first: compressed memory, with swap on disk to sit behind it later
- 2026-12-18T00:37Z started
- 2026-12-18T00:37Z Started, together with the first step of the guarantees' design (spec 32 section 2: the session's layout that keeps the desktop ahead of apps), because both set what systemd-oomd watches.
  - Branch base/memory
- 2026-12-18T00:38Z Agent (base/memory) started: plan is measure zram settings first on an existing aarch64 TEST image under HVF (run 50163240781's artifact), then build the zram and session-layout elements, then VM tests in CI
- 2026-12-18T00:59Z Local measurement rig works (aarch64 TEST image of main run 50163240781, sealed with throwaway keys, 4 GiB VM under HVF).
  - First findings: with no swap the kernel's OOM killer ends the biggest app (unit result oom-kill);
  - with zram at 100% of memory, zstd, a mix of library code, text, zero pages, sparse data and 15% random bytes compresses 2.5:1,
  - and oomd's swap rule (90% memory and swap) ended the hog's scope after 35 s with a 64 MiB session stand-in unaffected (worst 17 ms). user@.service delegates pids memory cpu (no io);
  - OOMScoreAdjust=100; active LSMs on aarch64 include bpf; gamemode sets clients' I/O priority to best-effort 0 by default and does not renice
- 2026-12-18T01:27Z Measured (4 GiB aarch64 VM, HVF; three apps of 1.7 GiB each with a stable 20% working set, 1.3 times memory): zram at 50% of memory cannot hold it (oomd's swap rule ends an app after 18 s);
  - at 100% and 150% all three run for 150 s with 16 s and 11 s of full memory stall, apps' working-set reads 38-55 ms, the session stand-in's worst delay 90-96 ms.
  - Compression 2.4:1 for the chosen content mix; zstd level 1 instead of 3 changed nothing measurable.
  - A runaway app is ended by oomd's swap rule (90% memory and swap) in 27-42 s; oomd's pressure rule (50% for 20 s) never fired in these runs.
  - Next: swappiness and page-cluster separately, oomd's pressure limit under thrashing, then the test script
- 2026-12-18T01:38Z Measured: swappiness 100 against 60 (page-cluster 0): 16 s against 20 s of full stall over 160 s, apps' working-set reads 35-64 ms against 35-108 ms, stand-in worst 90 against 150 ms;
  - 180 no better than 100;
  - page-cluster 3 no clear difference. oomd's pressure rule: app.slice's own full pressure peaks at 14-21% with healthy overcommit and 32-37% when apps thrash (each second of work taking 1-4 s), so 50% for 20 s never acts;
  - 30% for 10 s ended one app 47 s into thrashing and never acted on healthy runs. Chosen: zram 100% of memory (cap 16 GiB), zstd, swappiness 100, page-cluster 0, app.slice 30%/10 s plus the swap rule.
  - Now dry-running the VM test script locally
- 2026-12-18T01:43Z Commit c04b1dc on base/memory:
  - rouge/memory.bst (zram 100% of memory at most 16 GiB, zstd, zswap off, swappiness 100, page-cluster 0; session.slice CPUWeight 1000 and never oomd's; app.slice oomd swap rule plus 30%/10 s pressure, TasksMax 25%; app scopes TasksMax 4096),
  - integrity test M1 in a group of its own, specs 04, 24 and 32 updated.
  - The test script passed in the local aarch64 VM: oomd ended the hog's scope (2 processes) at 26 s, others and the stand-in kept running (worst 26 ms), fork bomb held at 4096 with the session able to start processes.
  - Pushed; base run started
- 2026-12-18T02:36Z First base run (50203498523): aarch64 image built;
  - booted locally under HVF, unmodified: zram0 3887 MiB zstd priority 100, zswap N, swappiness 100, page-cluster 0, session.slice CPUWeight 1000 and app.slice watched by oomd (session.slice not), hog's scope ended by oomd at 42 s with the others running, fork bomb held at 4096.
  - Found and fixed: the test script was not installed in the TEST image, and a PAM session with no terminal is classed background by logind (the test now asks for class user).
  - Pushed the fix, which cancels that run
- 2026-12-18T02:59Z Waiting on CI capacity: base run 50210677815 (pushed 01:47 UTC) had its image jobs queued until 02:36, 49 minutes before starting, behind other branches' runs.
  - Meanwhile: merged main into base/memory locally (spec 32 rewritten, D173), oomd now described as the protection until the memory guard exists and the backstop after;
  - to be pushed once this run's M1 result is read, for the final run on the merged tree
- 2026-12-18T03:30Z Base run 50210677815: both images built;
  - integrity M1 PASSED on x86_64 (KVM, 4 GiB):
  - zram0 3887 MiB zstd priority 100, a class-user PAM session, oomd watching only app.slice, the hog's scope (2 processes) ended by oomd at 21 s with result oom-kill
  - and the manager's line 'systemd-oomd killed 2 process(es)', the other apps and the stand-in running (worst 24 ms), the serial shell's worst answer 0.3 s, fork bomb held at 4096, M1 took 78 s.
  - Waiting for the other groups (S1 checks the preset change)
- 2026-12-18T03:55Z Base run 50210677815 (3c11e39): images on both architectures, integrity boot (S1 with the new preset line), tamper-1, memory (M1), accounts and updates all passed;
  - tamper-2 was still running when I pushed the merge of main (e1748f4), which cancelled it. Final run on the merged tree: 50220708950
- 2026-12-18T05:04Z Final base run 50220708950 on the merged tree (e1748f4): success. Images on aarch64 and x86_64; integrity boot (S1), tamper-1, tamper-2, graphics and memory (M1), accounts and updates all passed.
  - Agent's work on the branch is finished and ready for the coordinator's review; nothing ticked. Scratch left: build/memory-scratch (60 KB of scripts and result files)
- 2026-12-18T05:06Z Run 50220708950 (branch with main merged, e1748f4) green in every job;
  - merged into main by the coordinator (03caf72) after reading the element, the zram script and units, the kernel settings and the slice settings; the memory elements added to os/tools/own-elements;
  - branch deleted. Main's run 50229568344 (first with the new job layout and the memory group together) and a check on the lab desktop remain before this is marked done.
  - Coordinator decisions from the report: logind is the only seat owner in the product, seatd stays only in the TEST image until the graphics tool starts its compositor in a logind session;
  - gamemode is to be dropped or shipped with our own settings (follow-up task)
- 2026-12-18T05:45Z Lab check on the x86_64 test machine (32 GB, Nvidia), by the coordinator, on the lab image built from main at 03caf727 (update: 66 MiB in 4 s, back after 56 s, 0 failed units, start-up 15.3 s as before):
  - zram0 16384 MiB (the cap), zstd, priority 100, zswap off, swappiness 100, page-cluster 0, oomd active;
  - session.slice CPUWeight 1000 and not watched by oomd, app.slice watched with the swap rule and 30%/10 s pressure, TasksMax 63474 (25%);
  - the fork bomb held at 4096 tasks in its scope while a new session program could still start, and the kernel's console line names the scope; nothing left after cleanup.
  - The pressure part was not run there (it takes the machine for minutes; M1 covers it in every build).
  - One defect in the test tool, harmless: the fork-bomb part prints an awk error about a probe log that only the pressure part writes.
  - The lab job's new guard moved the lab tag to 03caf727 (its first run). Results in build/lab/results/memory-20261218 (not tracked)
- 2026-12-18T05:47Z checked: A zram swap device exists after start on both architectures, checked by a test in every build
- 2026-12-18T05:47Z checked: Size, compressor and kernel settings chosen, with the measurements behind them
- 2026-12-18T05:47Z checked: Under memory pressure in a VM the machine stays responsive and the heaviest group is ended, not the session
- 2026-12-18T05:47Z checked: Spec 04 and spec 24 say what was built
- 2026-12-18T05:47Z Main's run on the merge (50229568344, 03caf727) read by the coordinator: every job green, memory group (M1) in 6 min. Item 1 as it stands: the zram device is checked by M1 in every build on x86_64;
  - on aarch64 it was checked by the agent on the built image under HVF (no VM tests run on aarch64 in CI, as for every other group). Lab check done (entry above)
- 2026-12-18T05:47Z done
