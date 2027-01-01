---
id: T2274
title: Apple Silicon battery life and 5-workload power efficiency (kernel rev7, WKDM, and future offload work)
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-28
updated: 2027-01-01T19:58Z
---

## Goal

Reach best-in-class Apple Silicon battery life across all five daily workloads (static idle, light desktop, windowed 1080p60 video, browser 1080p60 video, and 120 fps nonstop scrolling) without giving up peak 3D performance or deep sleep.

Owner direction (2026-12-27): adopt the applicable battery and power-efficiency gains from upstream Apple Silicon Linux, compositor, and userspace work, and record the longer-term items as tracked future work.

Covers three layers: audited upstream kernel power fixes and hardware WKDM memory compression in our Apple kernel fork (mac), zero-copy hardware YUV direct scanout/underlay and damage clipping in our compositor (kit), and 0 Hz idle daemon discipline plus WKDM/E-core policy in the base system (os).

## Done when

- [x] Audit and integrate the already-merged upstream Apple Silicon power commits (#7352, #7648, #8698, #8716, #8718, #8815) into the next Apple kernel batch (rev7), with commit-by-commit audit records and D195 review
- [x] Evaluate and wire hardware Apple WKDM compression (CONFIG_CRYPTO_WKDM_APPLE / CONFIG_ZRAM_BACKEND_WKDM) with os-coordinator and verify on bare-metal M1
- [x] Coordinate compositor (YUV hardware underlay/direct-scanout, FB_DAMAGE_CLIPS, opaque interior blend skip, trackpad acceleration) with kit-coordinator and 0 Hz idle wakeup budget with os-coordinator
- [ ] Verify the 5-workload Apple Silicon battery scorecard (idle, light desktop, windowed video, browser video, nonstop scroll) with zero 3D or sleep regressions on bare-metal M1 (and later M5)

## Log

- 2026-12-28T01:45Z started
- 2026-12-28T01:45Z Owner direction (2026-12-27): adopt applicable Apple Silicon battery-life gains across kernel, compositor, and OS, and record longer-term items as future work.
  - Immediate rev7 kernel batch (already merged upstream since rev6, ready for commit-by-commit audit):
  - aurora-silicon/linux#7352 (brcmfmac: stop idle ps_nap retry storm when pm2_bcn_sleep_ret is unsupported).
  - aurora-silicon/linux#7648 (hci_bcm4377: runtime PM D3hot on hci_close and trim IRQ BAR2 MMIO).
  - aurora-silicon/linux#8698 (dwc3-apple: stop unused PROBE_PENDING USB-C ports in s2idle).
  - aurora-silicon/linux#8716 (thunderbolt: single-lane CLx on dual-lane USB4 ports and ACIO PM deadlock fix).
  - aurora-silicon/linux#8718 (drm/aurora: coalesce KICK hot-path locks and timeline GC).
  - aurora-silicon/linux#8815 (t6041 SMC fan guard keys).
  - Kconfig evaluation: CONFIG_CRYPTO_WKDM_APPLE and CONFIG_ZRAM_BACKEND_WKDM (hardware Apple WKDM memory compression already present in rev6 source tree, currently disabled).
- 2026-12-28T01:45Z Tracked Future Work — Open upstream kernel PRs to audit as they merge (M1-M5 cross-SoC):
  - aurora-silicon/linux#7641 (cpufreq/apple-soc: defer P-cluster unpark past IRQ-only idle wakes and cancel verify_timer).
  - aurora-silicon/linux#7651 (macsmc-hwmon: 300 ms per-sensor temperature TTL cache to cut synchronous RTKit SMC mailbox round-trips).
  - aurora-silicon/linux#7636 (drm/apple: batch 120 Hz IOMFB RTKit messages via recv_message_early ring).
  - aurora-silicon/linux#7347 (hci_bcm4377: quiesce Bluetooth to D3hot in s2idle when off or without wake peers).
  - aurora-silicon/linux#7362, #7363, #7470, #7537, #7538 (drm/aurora and apple-clpc: clear GPU effort 2 ms after drain on light paced workloads, turnaround feed-boost hysteresis, lower asymmetric P-core uclamp_min floor).
  - aurora-silicon/linux#7638-#7640 (E-core IRQ/worker steering and avoiding zero-util EAS wakes pinned to idle big cores).
  - aurora-silicon/linux#8721 (thunderbolt: XDomain property DAG amplification bound and tbnet RX/TX hardening).
  - Evaluate M1/M2 DCP multi-plane hardware underlay feasibility alongside firmware-27 underlay work.
- 2026-12-28T01:45Z Tracked Future Work — M3/M4/M5 firmware-27 and mini-LED power work (for M5 MacBook Air and newer models):
  - aurora-silicon/linux#7409, #7539, #7637 (drm/apple fw27 static-frame 24 Hz idle cache, decoupled 300 ms mini-LED BLM settle, and FB_DAMAGE_CLIPS compact sub-zone skip).
  - aurora-silicon/linux#7426 (drm/apple hardware linear NV12/P010 underlay plane beneath AR24/AB4H primary plane).
  - aurora-silicon/linux#7632, #7633, #7634 (cold-boot axi2af PCIe/NVMe idle fabric gating and lowering 8 audited unused boot-CLKGATE domains to PWRGATE).
  - aurora-silicon/linux#7628 (opt-in unplugged DP2HDMI rail gate while keeping hotplug IRQ live).
  - aurora-silicon/linux#7631 (SN012776 speaker amplifier shutdown-dance).
  - aurora-silicon/mesa#4631, #4633, #4702 (AGX compiler and M5/G17+ efficiency work when M5 Mesa bring-up starts).
- 2026-12-28T01:45Z Tracked Future Work — Compositor, media pipeline, and OS idle discipline (coordinated with kit-coordinator and os-coordinator):
  - Compositor (kit): zero-copy hardware YUV (NV12/P010) direct scanout and transparent-hole underlay planes in desktop/compositor/ paired with T2078 VA-API hardware decode so video playback leaves the GPU asleep.
  - Compositor (kit): DRM FB_DAMAGE_CLIPS support, 32 px TBDR damage snapping, and opaque rounded-interior blend skip (explicitly skip linear RGB scrolling underlay, which upstream measurements showed increased DRAM bandwidth and broke Display P3/sRGB parity).
  - Browsers (kit/os): Wayland native video layers in Firefox and Wayland NV12/P010 video overlay promotion in Chromium once hardware decode and compositor YUV underlay are active.
  - Input (kit): review Apple Silicon built-in trackpad pointer acceleration curve (upstream noted libinput's adaptive curve feels ~2.5x too fast on slow precise movements compared to macOS).
  - OS/base (os): 0 Hz idle wakeup budget check across Rouge background daemons, E-core steering for routine background tasks without pinning idle wakes to big cores, and hardware WKDM zram/zswap integration.
- 2026-12-28T01:49Z Owner direction (2026-12-27): 'Make sure we’re also building the tooling so that we can measure all this and prove the gains we’re making. It’s not enough to use other people’s numbers and code, we will want to actually prove what rouge is capable of.'
  - Tooling plan (hardware/apple/hil/power-bench.py + unit tests):
  - Pure Python 3 stdlib (python3 -I) repeatable Apple Silicon power and battery benchmark harness covering DPMS-off floor, static idle, light desktop, windowed video, browser video, nonstop scroll, and WKDM-vs-zstd zram/zswap comparison.
  - Samples macsmc-battery (power_now, energy_full, status) + all discovered macsmc_hwmon power rails, GPU/DCP/mailbox IRQ rates, per-process context-switch wakeup rates and CPU time (0 Hz idle daemon audit), cpufreq/cpuidle E- vs P-cluster residency, and display/backlight state.
  - Emits structured JSON into untracked build/ paths and includes a built-in 'compare before.json after.json' diff table (median/min W, % delta, projected battery hours, GPU IRQ/s, top waking daemons) to prove every gain and catch regressions.
- 2026-12-28T01:49Z Coordinated with kit-coordinator (#14616) and os-coordinator (#14617). os-coordinator (#14620) agreed to WKDM as a variant=apple-only option once audited and measured against zstd (pages/s, ratio, light-load power, incompressible-page behavior), asked for any base daemons waking at idle by name and wakes/min, and reserved a clean rev7 kernel slot after the sixteenth joint branch.
- 2026-12-28T01:51Z Owner follow-up (2026-12-27): 'Because we also need to be able to identify regressions and prevent load creep over time as we add more features.'
  - Added hard regression gates to power-bench.py compare (--fail-on-regression-pct, --max-idle-wakes-per-min with explicit --allow-daemon list, --max-gpu-irq-per-sec) and chronological JSONL trend tracking (--append-history / history subcommand) so every kernel, compositor, and OS update is checked against prior baselines and gradual load creep is caught by exact daemon/commit.
- 2026-12-28T02:04Z Landed Apple Silicon power/battery benchmarking, idle-wakeup auditing, regression gating, and longitudinal trend tool at hardware/apple/hil/power-bench.py with 19 offline unit tests (46/46 total hil tests pass) and verified live over SSH on bare-metal M1 (dpms-off blank/restore, auto-discovered macsmc_hwmon rails, multi-threaded /proc/<pid>/task/*/status userspace daemon audit, kernel-thread separation, wkdm-zram graceful skip, compare regression gates, and history JSONL).
- 2026-12-28T02:04Z Completed WKDM kernel audit (os-coordinator #14634/#14635): safe to enable CONFIG_ZRAM_BACKEND_WKDM=y opt-in in rev7 (paired with CONFIG_ZRAM=m and kernel.bst assertion, preceded by a 4-line defense-in-depth zero-tail/bounds hardening commit; zram stays zstd default until measured against wkdm on bare-metal M1). Shared bare-metal M1 idle wakeup audit with os-coordinator (#14656/#14659), who opened a base child task under T2274 enforcing <= 1 wake/min at idle for base services; also identified 1 Hz IDLE_POLL_TIMEOUT_MS in os/services/audio-dsp/src/pcm_linux.rs for our own audio-dsp daemon.
- 2026-12-28T02:04Z kit-coordinator (#14638) opened a desktop child task under T2274 for hardware YUV video plane scanout/underlay, FB_DAMAGE_CLIPS, and opaque-interior blend skip, and noted Apple Silicon trackpad pointer acceleration on the touchpad task.
- 2026-12-28T02:11Z checked: Coordinate compositor (YUV hardware underlay/direct-scanout, FB_DAMAGE_CLIPS, opaque interior blend skip, trackpad acceleration) with kit-coordinator and 0 Hz idle wakeup budget with os-coordinator
- 2026-12-28T02:11Z Landed commit-by-commit kernel rev7 audit (hardware/apple/docs/kernel-audit/7.4.0-aurora-20261228.md, main 54018dc92): 144 non-merge commits (9a4bffc4757b..7aeb0afd7ccd), 0 RED, 0 new YELLOW, 0 drop/hold, 7 deterministic rebase collisions documented.
  - Shared signed-in M1 session idle wakeup tables (all threads summed), 30s system D-Bus sender/member counts, and power-bench.py (main 27418f04b) with os-coordinator (#14663 -> #14665, T2279) and idle notes with kit-coordinator (#14664).
  - Delegated two parallel implementation tasks: rev7 kernel rebase + WKDM zero-tail/bounds hardening commit on branch rouge-apple-7.4-rev7 (before independent D195 review), and event-driven zero-idle-wakeup fix for rouge-audio-dsp.
- 2026-12-28T02:21Z Completed rouge-audio-dsp zero-idle-wakeup fix on branch mac/t2274-audio-dsp-idle (dcfea90bd): replaced IDLE_POLL_TIMEOUT_MS=1000 with event-driven poll([loopback_ctl, stop_eventfd], -1) using @io-event eventfd compatible with SystemCallFilter=@system-service ~@ipc; 53/53 cargo test, clippy, abi_check.c, log-lines, and service-check pass. Sent to os-coordinator (#14686) for review/inclusion with T2279.
  - Completed rev7 kernel rebase (47 carried commits + 1 WKDM zero-tail/bounds hardening commit on branch rouge-apple-7.4-rev7 at 005b00ff71d2); independent D195 pre-push reviewer is auditing all 48 commits before tagging and pushing.
- 2026-12-28T02:28Z Independent D195 pre-push reviewer approved all 48 commits on rouge-apple-7.4-rev7 (005b00ff71d2: 47 rebased Rouge commits + WKDM zero-tail/bounds hardening commit).
  - Pushed branch rouge-apple-7.4-rev7 and signed tag rouge-apple-7.4.0-rev7 to rougeos/linux-apple.
  - Pushed branch mac/kernel-rev7 (ac0aa137886a) updating variants/apple/kernel.bst, kernel-licenses.bst, defconfig-fragment (opt-in CONFIG_ZRAM_BACKEND_WKDM=y + paired assertions), and os/docs/upstream.md; started Apple CI run 52209672142 and notified os-coordinator (#14694).
  - Also relaxed audio-dsp wakeup test upper bounds to 2 s per os-coordinator (#14690 -> d68b266a1 on mac/t2274-audio-dsp-idle, 53/53 pass, queued for seventeenth joint branch).
- 2026-12-28T03:03Z os-coordinator (#14766) accepted rouge-audio-dsp idle-wait branch mac/t2274-audio-dsp-idle (29cb95453) after reading all three commits and both outside readings; queued for the seventeenth joint branch (branch frozen).
  - Kernel rev7 (mac/kernel-rev7, variant-only Apple CI run 52210117679) keeps its standalone landing slot after the sixteenth joint branch, pending bare-metal M1 WKdm-vs-zstd measurements and the rev6-to-rev7 patch-by-patch summary.
- 2026-12-28T03:55Z Variant-only Apple CI run 52210117679 on mac/kernel-rev7 (017f196cc) passed green (lint sources, variant apple aarch64, paired CONFIG_ZRAM/ZRAM_BACKEND_ZSTD/ZRAM_BACKEND_WKDM assertions, variant-check, throwaway seal).
  - Sealed and booted rev7 on bare-metal M1 (0 failed units, 16 KiB pages, /sys/block/zram0/comp_algorithm advertises [zstd] wkdm, zero new kernel errors/warnings).
  - Verified rev6->rev7 power-bench.py (no idle/DPMS regression), verified substantial M1 memory-bandwidth improvement from T8103 DCS0 PMPv1 counters, and verified WKdm vs zstd across five O_DIRECT SHA-256 bit-exact corpora (including lossless incompressible ZRAM_HUGE handling) plus sustained light-load paging power.
  - Sent bare-metal WKdm-vs-zstd measurements and complete rev6->rev7 range-diff to os-coordinator (#14766 reply); branch mac/kernel-rev7 is ready for its standalone landing slot after the sixteenth joint branch.
- 2026-12-28T04:07Z os-coordinator (#14809) accepted mac/kernel-rev7 (017f196cc) after reading all five rebased adjustments, the WKdm commit, and the element changes. Branch frozen; lands alone as one squashed commit immediately after the sixteenth joint branch (run 52221675647).
  - Future work note (per os-coordinator #14809): keep zstd default with wkdm opt-in for rev7; evaluate two-stage CONFIG_ZRAM_MULTI_COMP (wkdm fast primary + zstd cold-page recompression) later with a dedicated measurement of usable memory capacity on an 8 GB M1.
- 2026-12-28T04:50Z In the seventeenth joint branch (base/joint-17).
- 2026-12-28T06:30Z checked: Audit and integrate the already-merged upstream Apple Silicon power commits (#7352, #7648, #8698, #8716, #8718, #8815) into the next Apple kernel batch (rev7), with commit-by-commit audit records and D195 review
- 2026-12-28T06:30Z checked: Evaluate and wire hardware Apple WKDM compression (CONFIG_CRYPTO_WKDM_APPLE / CONFIG_ZRAM_BACKEND_WKDM) with os-coordinator and verify on bare-metal M1
- 2026-12-28T06:30Z os-coordinator (#15039) landed rouge-apple-7.4.0-rev7 + opt-in CONFIG_ZRAM_BACKEND_WKDM=y + paired kernel.bst assertions + os/docs/upstream.md updates on main at 5bafc31ce. Verified tree match and deleted merged branch mac/kernel-rev7 and its branch Actions caches.
- 2026-12-28T10:05Z Tracked Kconfig additions/removals for next Apple kernel batch (rev8, coordinated with os-coordinator #15189 and #15444):
  - Enable CONFIG_IP_ADVANCED_ROUTER=y and CONFIG_IP_MULTIPLE_TABLES=y (specs/42-networks.md per-link routing tables, matching aarch64 base T1917) with paired kernel.bst assertions.
  - Disable CONFIG_USB4_NET (matching T1917; keep CONFIG_USB4 and CONFIG_USB4_APPLE_SOC for docks/displays/storage) and audit CONFIG_USB4_STREAM / CONFIG_USB4_CONFIGFS.
  - Pick up aurora-silicon/linux#8721 (Thunderbolt XDomain DAG amplification bound) once merged upstream alongside open battery/power PRs.
- 2026-12-28T13:46Z Landed built-in 5-workload benchmark drivers, calibrated display brightness mismatch guard (--fail-on-brightness-mismatch), and --profile quick|standard|steady (up to 300 s steady-state windows) in hardware/apple/hil/power-bench.py (main c2519e068; 56/56 HIL unit tests pass under python3 -I -B -W error).
- 2026-12-28T13:56Z The sound protection's quiet wait is on main with the seventeenth joint branch.
- 2026-12-28T14:02Z os-coordinator (#15882) landed our rouge-audio-dsp eventfd/60s-backstop idle-wakeup fix in the seventeenth joint branch on main alongside ghcr.io/rougeos/rouge-apple-dev (D449) and T2279 base idle fixes; deleted merged branch mac/t2274-audio-dsp-idle.
- 2026-12-28T14:13Z Independent D195 pre-push reviewer approved all 48 rebased commits on rouge-apple-7.4-rev8 (f61b909ae24f: 47/48 patch-identical vs rev7, 1 trivial apple-kunit.c context shift, 0 new commits; base b9f347a8018c audited in 7.4.0-aurora-20261228b.md on main b25b7aebb).
  - Signed tag rouge-apple-7.4.0-rev8 and pushed branch/tag to rougeos/linux-apple.
  - Pushed mac/kernel-rev8 (47a1c307d) pinning rev8 with T1917 Kconfig parity (CONFIG_IP_ADVANCED_ROUTER=y, CONFIG_IP_MULTIPLE_TABLES=y, CONFIG_IPV6_ROUTER_PREF=y asserted; USB4_NET pruned and USB4_NET/USB4_STREAM asserted absent; os/docs/upstream.md updated); started variant-only Apple CI run 52312565972.
- 2026-12-28T15:53Z Variant-only Apple CI run 52312565972 on mac/kernel-rev8 (47a1c307dc, rouge-apple-7.4.0-rev8) passed 100% green (98.5 min: lint sources, variant apple aarch64, CONFIG_IP_ADVANCED_ROUTER/IP_MULTIPLE_TABLES/IPV6_ROUTER_PREF/ZRAM/WKDM assertions, USB4_NET/USB4_STREAM absent assertions, variant-check, throwaway seal). Branch frozen and handed off to os-coordinator for merge.
- 2026-12-28T17:35Z Tracked Kconfig addition for next Apple kernel batch (rev9, per os-coordinator #16665 / T104): enable CONFIG_NLS_UTF8=m in os/files/variants/apple/kernel/defconfig-fragment with matching assertion in kernel.bst before the twenty-second joint branch adds need NLS_UTF8 ym to os/tools/kernel-required-options.
- 2026-12-28T19:14Z os-coordinator (#16939) landed rouge-apple-7.4.0-rev8 (with T1917 routing/IPv6/USB4 Kconfig parity) on main at c679471ad alongside T1796 Mac Command shortcut default, T2252 Bluetooth service, and desktop 64, and started the second signed ghcr.io/rougeos/rouge-apple-dev publication (T1877). Verified tree match and deleted merged branch mac/kernel-rev8 and its caches.
- 2026-12-30T19:23Z Ran live bare-metal power-bench.py (standard 60 s profile: static-idle, idle-audit, wkdm-zram) on 1.20261230.10080 (rev10, local untracked artifact in build/t2274/power-bench-rev10.json):
  - Confirmed 0.0 GPU IRQ/s at idle and verified WKDM zram throughput wins over zstd on structured and incompressible workloads.
  - Shared idle daemon wakeup audit findings with os-coordinator over agentcom for future battery-life cuts.
- 2027-01-01T12:02Z Verified s2idle + deep (S2R) wake and ran power-bench.py on M1 Air Image 39 (1.20270101.10873, 523e09fb31, local artifact build/t2274/power-bench-image39.json):
  - Sleep/wake via apple-pmu-rtc (/sys/class/rtc/rtc1/wakealarm): s2idle PASS (success=1, fail=0, ~1.05s) and deep S2R PASS (success=2, fail=0, ~0.93s); 0 failed units, Wi-Fi/audio/backlight/qa session all recovered cleanly with 0 IOMMU/DART/kernel errors.
  - Power (qa active desktop, 33.3% backlight 140/420, AC): 3.503 W median (3.483 W min), 0.0 GPU IRQ/s, 16 DARTs suspended; WKDM vs zstd confirmed (696k vs 44k pages/s on heap_structs).
  - Idle wakeup audit caught active load creep (2403 total wakes/min, 31 flagged): kit-system session (255.5/m) + 3x kit-system power polling UPower (upowerd 263.5/m, dbus-daemon 188-264/m), pasta (227.5+211.6/m), rouge-permissions (179.6/m), iio-sensor-proxy (107.8/m, PropertiesChanged ~0.8 Hz in static dark room), rouge-accounts (91.8/m), rouge-person-net (87.8/m x2), rouge-memory (59.9/m). Shared exact PIDs and D-Bus monitor receipts with kit-coordinator and os-coordinator.
- 2027-01-01T19:58Z Image 42 (1.20270101.11325, 2a33c949aa) live M1 Air idle-wakeup, power-bench, T3056, and T2901 power measurements:
  - Settled 60s wakes-all.py (non-admin qa, 10.5+ min idle, build/t2279/air-42-on.txt & air-42-off.txt): load dropped 0.07 -> 0.01 (BL=204); kit-system:session 251/m -> 0/m, rouge-permissions 180/m -> 0/m, rouge-accounts greet 60/m -> 0/m (84 -> 24/m), kit-system:power 78/m -> 4/m, dbus-daemon 267/m -> 97/m (ON) / 44/m (OFF), upowerd 116/m -> 34/m, systemd-logind 85/m -> 16/m (ON) / 0/m (OFF), rouge-idle-guard 31/m -> 0/m.
  - True DPMS-Off dark locked screen: 0.774 W mean (min 0.752 W, max 0.967 W).
  - T3056 locked-screen reduced motion at BL=200-204: static desktop 4.334 W vs locked isMotionReduced=true 4.362 W (0 frames, +0.03 W) vs locked default moving 6.974 W (+2.64 W).
  - T2901 exact 1440x900 shrink vs 1280x800 exact at identical BL=219 (SMC Total System Power on AC): rest 4.463 W -> 4.482 W (+0.019 W, 0 frames), 60Hz window drag 5.220 W -> 5.287 W (+0.067 W, 59.4 fps, 0 late frames).
  - Saved build/t2274/power-bench-image42.json and appended build/t2274/history.jsonl (GPU IRQ/s = 0.0).
