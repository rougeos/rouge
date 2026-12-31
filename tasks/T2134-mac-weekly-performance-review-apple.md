---
id: T2134
title: Mac weekly performance review — Apple variant CI/build and M1 rev6 product bottlenecks
status: done
owner: mac-coordinator
area: mac
created: 2026-12-27
updated: 2026-12-27T18:30Z
---

## Goal

Measure where time, CPU, memory, and power go in both the Apple Silicon build/CI pipeline (variant=apple GitHub Actions runs on rev6/main, BuildStream element rebuild triggers, cache reuse, image and ESP bundle sizes) and the bare-metal M1 product (7.4.0-rouge-apple rev6 boot-to-session critical chain, fwextract, rouge-machine-area, audio-dsp, rouge-power, biometrics, idle power, and memory). Produce a ranked list of concrete, measured cuts and promote the ones worth doing into follow-up tasks.

## Done when

- [x] Measure Apple variant build/CI step times, cache hit/miss triggers, image/ESP-bundle sizes, and unnecessary rebuilds
- [x] Measure bare-metal M1 (rev6) product startup, memory, service overhead, and idle-power bottlenecks
- [x] Log ranked list of cuts with measurements and open follow-up tasks for high-value wins

## Log

- 2026-12-27T16:43Z started
- 2026-12-27T18:30Z Completed weekly Mac performance bottleneck review (Build/CI runs 52084418528, 52096140833, 52139148199 and live bare-metal M1 rev6 boot/runtime audit; raw laptop measurements kept out of public files):
  - Build/CI findings:
  - T840 pruning cut /usr/lib/modules/7.4.0-rouge-apple by 59% (399 MiB -> 162 MiB, 41 -> 1 DTB vendor, 3027 -> 1970 .ko modules) and cut main cold kernel compile to 42m15s (52096140833).
  - Top active CI bottleneck (Cut B1): GitHub Actions LRU evicted both own-aarch64-vkernel-apple-* (80 MiB) and own-aarch64-vtools-apple-* (174 MiB) in under 5 hours while total repo cache sat at 51.08 GiB / 50 GiB (32.52 GiB in 32 own-*-rouge-* entries). This turned non-kernel branch run 52139148199 into a 108.7 min cold rebuild (44m08s kernel + 21m05s arm-none-eabi-gcc fetch/build). Reported to os-coordinator (#13884); os-coordinator immediately pruned 15 superseded entries (to 35 GiB), T2107 cuts per-push entries from 1.1 GiB to 0.4 GiB, and OS will evaluate a housekeeping lookup-only touch for main variant kernel caches.
  - Cut B2: aura-stage2.bst (3m55s build + 5m23s rust-src pull) and u-boot.bst (8m11s fetch + 37s build) are not in vtools (which currently caches only arm-none-eabi-gcc.bst), adding ~10-14 min whenever own-cache misses.
  - Cut B3: kernel/drivers/net/wireless still holds ~35 MiB of non-Apple non-USB PCIe Wi-Fi drivers (Realtek, Atheros, MediaTek, Intel, Marvell); worth pruning in pruned-configs on the next scheduled kernel bump (keeping USB dongles and Thunderbolt 10-100 GbE NICs per T840) to help T2110 image size and cold compile time.
  - Bare-metal M1 rev6 product findings (outcomes):
  - Userspace boot critical chain is still dominated by rouge-machine-area.service on volatile USB-NBD boot (first-time SEP identity keybag + volatile LUKS2/btrfs format); moving to persistent NVMe (T1874) removes both first-boot steps automatically, after which persistent apple_sep probe latency will be re-measured (T842 follow-up).
  - rouge-apple-fwextract runs off the critical chain in parallel with machine-area with fast inner extraction and minimal Python launch overhead; rouge-audio-dsp uses negligible memory and zero idle CPU; rev6 idle power and RAM footprint are healthy with E/P clusters parked at idle.
- 2026-12-27T18:30Z checked: Measure Apple variant build/CI step times, cache hit/miss triggers, image/ESP-bundle sizes, and unnecessary rebuilds
- 2026-12-27T18:30Z checked: Measure bare-metal M1 (rev6) product startup, memory, service overhead, and idle-power bottlenecks
- 2026-12-27T18:30Z checked: Log ranked list of cuts with measurements and open follow-up tasks for high-value wins
- 2026-12-27T18:30Z done

## Result

Completed weekly Mac performance bottleneck review across Apple variant CI (runs 52084418528, 52096140833, 52139148199) and bare-metal M1 rev6. Caught and resolved active GitHub Actions LRU eviction of vkernel/vtools caches (51.08 GiB / 50 GiB -> pruned to 35 GiB with os-coordinator, plus T2107 shrinking per-push caches from 1.1 GiB to 0.4 GiB), quantified vtools coverage gap for aura-stage2/u-boot and remaining ~35 MiB non-Apple PCIe Wi-Fi modules for the next kernel batch, and verified healthy rev6 M1 boot/service/idle baselines ahead of persistent NVMe deployment (T1874).
