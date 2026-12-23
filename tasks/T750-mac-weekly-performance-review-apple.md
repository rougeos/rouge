---
id: T750
title: Mac weekly performance review — Apple Silicon CI builds and M1 product timings
status: done
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T11:06Z
---

## Goal

Measure build-system and product performance bottlenecks for the Apple Silicon variant: variant CI cold/warm kernel build times and cache eviction impact, local build/test queue waits, boot-to-session timing on bare-metal M1, fwextract boot duration, audio-dsp latency and CPU overhead, and idle/display power draw.

Produce a ranked list of measured cuts and open focused follow-up tasks for the highest-impact ones.

## Done when

- [x] Measure and record variant CI cold/warm build times, cache behavior, and local verification waits from recent runs
- [x] Measure bare-metal M1 boot timing (systemd-analyze blame/critical-chain), fwextract duration, audio-dsp CPU/latency, and idle power on 7.4.0-rouge-apple rev2
- [x] Rank top bottlenecks by measured impact with concrete cuts and log findings on the task

## Log

- 2026-12-23T11:04Z started
- 2026-12-23T11:05Z Measured variant=apple (aarch64) CI build and cache step timings across 4 recent green runs (50945073962, 51085814323, 51143856225, 51273535864):
  - Cold Apple kernel builds (vkernel cache miss/new pin): Build=5061s (84.4m, run 51085814323, 97.3m total) and Build=4891s (81.5m, run 51273535864, 93.2m total) — 87% of total job time compiling ~3,077 modules on 4-vCPU ubuntu-24.04-arm.
  - Warm Apple kernel builds (vkernel cache hit): Build=585s (9.8m, run 50945073962, 21.7m total) and Build=890s (14.8m, run 51143856225, 22.0m total) — saving ~71.7 min per run.
  - Non-build warm overhead: cache restore+import 74-293s, export+upload 129-180s, variant-check 57-58s, TEST sealing (3,077 signed modules + initramfs rebuild) 134-189s.
  - Local Mac verification contention: host load avg spiked to 36-63 during concurrent multi-team OrbStack builds, inducing >85 ms QEMU vCPU stalls on T600 G1; offloading G1 to the idle 24-core x86_64 lab PC achieved 0 underruns across 600s.
- 2026-12-23T11:05Z checked: Measure and record variant CI cold/warm build times, cache behavior, and local verification waits from recent runs
- 2026-12-23T11:05Z Measured bare-metal M1 (J313, 7.4.0-rouge-apple rev2, 0300da2a) boot, service, audio, and power timings:
  - systemd-analyze time: 362 ms kernel + 33.161 s USB-NBD initrd + 23.256 s userspace (graphical.target @ 23.041 s).
  - Critical chain userspace bottlenecks:
  - rouge-machine-area.service: 9.365 s total (1.00 s keeper dispatch + 5.394 s apple_sep cold boot & first-boot keybag provisioning + 2.80 s first-boot LUKS2/btrfs creation under volatile=state).
  - systemd-udev-settle.service: 1.639 s blocking sysinit.target before machine-area or fwextract start.
  - rouge-apple-fwextract.service: 1.700 s wall time vs 370.3 ms actual APFS extraction (1.33 s = 78% is Python startup/imports/sandbox overhead); rouge-apple-wireless-load.service adds 0.91 s serially after it.
  - Audio DSP (T600 Stage 1): 29.9 ms end-to-end D0p->speaker delay (600 s, 0 underruns, 58.3M samples); ~0.59% M1 CPU (168x realtime).
  - Idle power & memory (2560x1600 panel ON, console idle): 3.816 W total system power, 0.949 W SoC PMVC, 0.000 W P/E clusters, 39.2 C SoC die, 1,441 MiB RAM used / 15,408 MiB total.
- 2026-12-23T11:05Z checked: Measure bare-metal M1 boot timing (systemd-analyze blame/critical-chain), fwextract duration, audio-dsp CPU/latency, and idle power on 7.4.0-rouge-apple rev2
- 2026-12-23T11:05Z Ranked bottleneck cuts by measured impact:
  - 1. Batch Apple kernel pin bumps and protect own-aarch64-vkernel-apple-* cache hits (saves ~71.7 min/run; batching T597+T470+T595 already saved ~143 CI minutes). Longer term, evaluate trimming unused non-Apple modules in defconfig-fragment to shrink both the ~82 min cold compile and the 189 s 3,077-module signing step.
  - 2. Cut 1.3 s from rouge-apple-fwextract boot wall time (78% Python startup overhead) and close T473 (APFS inner-node binary search + RSS bound) when fwextract next touches the tree.
  - 3. Measure persistent-NVMe (non-volatile) rouge-machine-area.service time once installed locally: separates one-time first-boot keybag/LUKS2 creation (~4.7 s) from steady-state SEP boot (~3.5 s) and tests whether earlier apple-sep loading can overlap udev/sysinit.
  - 4. Keep real-time latency gates (such as T600 G1) off heavily loaded local QEMU VMs and on the idle lab PC or bare-metal M1.
- 2026-12-23T11:05Z checked: Rank top bottlenecks by measured impact with concrete cuts and log findings on the task
- 2026-12-23T11:06Z done

## Result

Measured Mac variant CI and bare-metal M1 (7.4.0-rouge-apple rev2) performance bottlenecks. Top build limit is cold 4-vCPU kernel compilation (~82 min vs ~10-15 min warm, 87% of job time); top M1 userspace boot limits are rouge-machine-area.service (9.37 s including 5.39 s SEP boot/first-boot keybag + 2.80 s first-boot LUKS2), systemd-udev-settle (1.64 s), and rouge-apple-fwextract (1.70 s wall vs 370 ms extraction).
