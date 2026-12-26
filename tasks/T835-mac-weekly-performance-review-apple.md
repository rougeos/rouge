---
id: T835
title: Mac weekly performance review — Apple variant build/CI and M1 product bottlenecks
status: done
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T13:51Z
---

## Goal

Measure where time, CPU, memory, and power go in both the Apple Silicon build/CI pipeline (variant=apple GitHub Actions runs, BuildStream element dependencies, initramfs/kernel rebuild triggers, cache reuse) and the bare-metal M1 product (boot-to-desktop time, fwextract, machine-secret, compositor/GPU, idle power, audio-dsp).

Produce a ranked list of concrete, measured cuts and promote the ones worth doing into follow-up tasks.

## Done when

- [x] Measure Apple variant build/CI step times, cache hit/miss triggers, and unnecessary rebuilds
- [x] Measure bare-metal M1 product startup, memory, latency, and idle-power bottlenecks
- [x] Log ranked list of cuts with measurements and create tasks for high-value wins

## Log

- 2026-12-23T13:44Z started
- 2026-12-23T13:50Z Completed Mac weekly performance bottleneck review (Build/CI and bare-metal M1 j313 7.4.0-rouge-apple rev2):
  - Build/CI baselines: cold variant=apple kernel runs 89-122 min vs 21.6 min warm; /usr/lib/modules/7.4.0-rouge-apple = 399 MiB (144 MiB dtbs across 41 arm64 SoC vendors + 250 MiB across 3,027 uncompressed .ko modules); initramfs = 88.4 MB sealed / UKI = 111.6 MB.
  - Live M1 boot/runtime baselines (USB-NBD volatile boot): 56.78s total (362ms kernel + 33.16s initrd incl. 26.66s USB-NBD wait + 23.26s userspace); userspace critical chain: systemd-udev-settle (+1.64s) -> rouge-machine-area (+9.37s: 5.39s apple_sep first-boot probe + 2.80s volatile LUKS2/btrfs) -> rouge-dev-user (+7.94s); fwextract = 1.70s wall (370ms inner); idle power healthy at 3.95 W panel ON (0.01 W E-cluster, 0 W P-cluster) / 2.02 W panel OFF; RAM 1,734 / 15,408 MiB; GPU/compositor 0.25-1.22 ms/frame @ 60 Hz.
  - Ranked cuts promoted to follow-up tasks:
  - B1 -> T839 (os): narrow VARIANT_KERNEL_KEY in os/tools/ci-keys to kernel/relink-kit inputs + seed main vkernel cache (-68 to -100 min per non-kernel feature-branch CI run, -150 MiB cache churn/run).
  - B2 -> T840 (mac): prune 40 non-Apple vendor DTBs (-140 MiB) and non-Apple arm64 SoC modules (3,027 -> ~400-600) in next kernel batch (-40 to -55 min cold compile, -370 to -500 MiB image, -40 to -50 MB initramfs/UKI).
  - P1 -> T841 (mac): remove systemd-udev-settle.service from rouge-apple-fwextract.service (-1.5 to -1.75s off every M1 boot critical chain).
  - P2 -> T842 (mac): measure persistent NVMe apple_sep probe latency, lower machine-secret POLL_INTERVAL 100ms -> 10-20-50ms backoff, and evaluate early apple-sep load overlap.
  - Already tracked cuts (no duplicate tasks): B3 -> T749 Rank #4 (split config.bst post-T600/T477), P4 -> T473 (fwextract APFS binary search & RSS), P5 -> T601/T603/T605/T615 (guard ALS poll rate >=500ms and PM states).
- 2026-12-23T13:51Z checked: Measure Apple variant build/CI step times, cache hit/miss triggers, and unnecessary rebuilds
- 2026-12-23T13:51Z checked: Measure bare-metal M1 product startup, memory, latency, and idle-power bottlenecks
- 2026-12-23T13:51Z checked: Log ranked list of cuts with measurements and create tasks for high-value wins
- 2026-12-23T13:51Z done
