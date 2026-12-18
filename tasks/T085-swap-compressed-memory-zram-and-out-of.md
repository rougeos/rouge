---
id: T085
title: Swap: compressed memory (zram) and out-of-memory handling, as the specs intend
status: in-progress
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-18T00:59Z
---

## Goal

The image has no swap of any kind today (checked on the lab desktop, 2026-12-17: no swap device, no zram device, swappiness 60; zswap is switched on in the kernel but does nothing without a swap device; systemd-oomd runs but no group is set for it to watch). The stated intent is compressed memory only (zram), with no swap on disk and no hibernation in v1 (spec 04, state table; spec 22). Build that: a zram swap device set up at start, its size, compressor and the matching kernel settings chosen from measurements, zswap off when zram is on, and systemd-oomd told what to watch, so that a machine short of memory slows down and then ends the heaviest app, and never freezes. Open points are Q162.

## Done when

- [ ] A zram swap device exists after start on both architectures, checked by a test in every build
- [ ] Size, compressor and kernel settings chosen, with the measurements behind them
- [ ] Under memory pressure in a VM the machine stays responsive and the heaviest group is ended, not the session
- [ ] Spec 04 and spec 24 say what was built

## Log

- 2026-12-17T21:58Z The owner decided on 2026-12-17 that swap on disk and hibernation are also needed (D165, task T086). This task is unchanged and goes first: compressed memory, with swap on disk to sit behind it later
- 2026-12-18T00:37Z started
- 2026-12-18T00:37Z Started, together with the first step of the guarantees' design (spec 32 section 2: the session's layout that keeps the desktop ahead of apps), because both set what systemd-oomd watches. Branch base/memory
- 2026-12-18T00:38Z Agent (base/memory) started: plan is measure zram settings first on an existing aarch64 TEST image under HVF (run 50163240781's artifact), then build the zram and session-layout elements, then VM tests in CI
- 2026-12-18T00:59Z Local measurement rig works (aarch64 TEST image of main run 50163240781, sealed with throwaway keys, 4 GiB VM under HVF). First findings: with no swap the kernel's OOM killer ends the biggest app (unit result oom-kill); with zram at 100% of memory, zstd, a mix of library code, text, zero pages, sparse data and 15% random bytes compresses 2.5:1, and oomd's swap rule (90% memory and swap) ended the hog's scope after 35 s with a 64 MiB session stand-in unaffected (worst 17 ms). user@.service delegates pids memory cpu (no io); OOMScoreAdjust=100; active LSMs on aarch64 include bpf; gamemode sets clients' I/O priority to best-effort 0 by default and does not renice
