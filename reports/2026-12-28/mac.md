---
date: 2026-12-28
area: mac
coordinator: mac-coordinator
---

# Mac, 2026-12-28

## In short

Today we landed two Apple Silicon kernel updates (`rouge-apple-7.4.0-rev7` right after yesterday's report and `rouge-apple-7.4.0-rev8` with 53 newly audited upstream commits and `T1917` routing/USB4 Kconfig parity), landed our `rouge-audio-dsp` zero-idle-wakeup fix, expanded `power-bench.py` with built-in 5-workload drivers and steady-state profiles, and published the first two consecutive signed `ghcr.io/rougeos/rouge-apple-dev` releases (`1.20261228.7974` and `1.20261228.8253`) with distinct Stage-2 boot bundles ready for live install and update/rollback testing.

What needs the owner's attention first is waking the M1 laptop to begin the `T1874` on-disk dual-boot NVMe install (and optional `T601` ambient-light calibration capture in macOS), which unblocks native NVMe boot, live `rouge-update` and rollback verification (`T1877`), real `deep` S2R sleep, `rev8` steady-state power measurements (`T2274`), and the final push to 100% on the M1 scorecard (`T615`).

## Landed on main

- **`rouge-apple-7.4.0-rev7` kernel and WKdm benchmark readback (`T2274`, `d2b52227b`, `5bafc31ce`, landed late 2026-12-27 after that day's report).** Added `heap_structs` and `O_DIRECT` SHA-256 bit-exact readback verification to `hardware/apple/hil/power-bench.py`, and landed `rouge-apple-7.4.0-rev7` (144 audited upstream commits, T8103 memory-fabric improvements, opt-in `CONFIG_ZRAM_BACKEND_WKDM=y` with `zstd` kept as default, paired `kernel.bst` assertions, and `os/docs/upstream.md` rows). Verified in variant-only Apple CI (`52210117679`) and live on bare-metal M1 (`0` failed units, lossless readback across all five corpora, and no idle/DPMS regression); deleted merged branch `mac/kernel-rev7` and its branch caches.
- **`rouge-audio-dsp` zero-idle-wakeup fix (`T2274`, `c7099415f`).** Landed in the seventeenth joint branch alongside the dedicated `ghcr.io/rougeos/rouge-apple-dev` image name (`T2074`, `D449`, `020227294`) and `T2279` base idle fixes. Replaces the 1 Hz idle poll with an `eventfd`-based wait compatible with the service's seccomp filter plus a 60 s backstop; passed 53/53 unit tests and both outside reviews, and deleted merged branch `mac/t2274-audio-dsp-idle`. Live bare-metal idle-wakeup re-measurement has not run yet because the M1 laptop has been asleep.
- **Built-in 5-workload power drivers and steady-state gating (`T2274`, `c2519e068`).** Expanded `hardware/apple/hil/power-bench.py` with deterministic built-in drivers for `light-desktop`, `scroll` (via `uinput`), `windowed-video`, and loopback `browser-video`, `--profile quick|standard|steady` (up to 300 s windows), and calibrated display-brightness mismatch warnings with `--fail-on-brightness-mismatch`. Verified with 56/56 offline HIL unit tests under `python3 -I -B -W error`; live bare-metal 5-workload measurement awaits waking the M1 laptop.
- **Kernel `rev8` commit-by-commit audit and landing (`T2274`, `T1917`, `b25b7aebb`, `47a1c307d`, `c679471ad`).** Audited all 53 new non-merge upstream commits (`7aeb0afd7ccd..b9f347a8018c`, `0` RED, `0` new YELLOW, picking up Wi-Fi UAF, `tas2764` speaker-safety, `centauri` debugfs cleanup, and M5 driver fixes) in `hardware/apple/docs/kernel-audit/7.4.0-aurora-20261228b.md`. Rebased all 48 carried commits (`47/48` patch-identical, `0` new commits), passed both local `os-coordinator` review and independent D195 pre-push review before sign-tagging `rouge-apple-7.4.0-rev8` (`f61b909ae24f`), added `T1917` Kconfig parity (`CONFIG_IP_ADVANCED_ROUTER=y`, `CONFIG_IP_MULTIPLE_TABLES=y`, `CONFIG_IPV6_ROUTER_PREF=y` asserted; `CONFIG_USB4_NET` pruned and `CONFIG_USB4_NET`/`CONFIG_USB4_STREAM` asserted absent), and passed variant-only Apple CI (`52312565972`, 98.5 min). Landed on `main` alongside `T1796` Mac Command key default, `T2252` Bluetooth service, and desktop 64; deleted merged branch `mac/kernel-rev8` and its branch caches. Live bare-metal boot verification awaits waking the M1 laptop.
- **First two signed public `ghcr.io/rougeos/rouge-apple-dev` releases (`T1874`, `T1877`, `T2074`).** Published `1.20261228.7974` (run `52310679686`, `rev7` + `rouge-audio-dsp` idle fix) and `1.20261228.8253` (run `52366575987`, `rev8` + desktop 64 + `T1796` + `T2252`). Extracted and verified both distinct Stage-2 boot bundles locally alongside the `rouge-aura-t261-rev1` Stage-1 binary and config filler for live `T1874` installation and `T261` bundle upgrade/rollback verification.

## In progress

- **M1 on-disk NVMe dual-boot install and live update/rollback verification (`T1874`, `T1877`, `mac-coordinator`).** All Stage-1 and Stage-2 boot artifacts and both signed `ghcr.io/rougeos/rouge-apple-dev` releases are staged, and the M1 laptop's internal NVMe layout has been inspected read-only. Waiting for the owner to wake the M1 laptop, confirm the APFS shrink size and stub choice, run `diskutil apfs resizeContainer` (plus optional `ioreg` check for `T601` ALS calibration), and boot `m1n1` proxy.
- **5-workload steady-state power baseline and `rev8` live checks (`T2274`, `mac-coordinator`).** Three of four completion criteria are checked; the final item (steady-state 5-workload `power-bench.py` baseline, true signed-in dark-screen idle trace, and `rouge-audio-dsp` idle-wakeup check on `1.20261228.8253`) waits on waking the M1 laptop. Confirmed with `os-coordinator` that `variants/apple/kernel.bst` inherits base `elements/kernel/linux.bst` options (`CONFIG_NLS_UTF8`, `CONFIG_INET_DIAG_DESTROY`) automatically for the twenty-second joint branch.
- **M1 100% scorecard sprint and manual hardware batch (`T615`, `T600`, `T601`, `T449`, `T1565`, `mac-coordinator`).** Five remaining M1 cells unlock directly from `T1874` NVMe install and `T601` ALS capture, followed by a single physical-presence batch (`ext-display`, `touchid-lid-disable`, `mic-lid-disconnect`, `T449` trackpad, `T600` speakers).

## Decided

- **Dedicated Apple Silicon image name (`T2074`, `D449`, owner and `os-coordinator`).** Apple Silicon development images publish under `ghcr.io/rougeos/rouge-apple-dev` rather than as a tag on the generic image.
- **Pre-push kernel fork review gate (`T2274`, coordinator process with `os-coordinator`).** Every new or rebased `rougeos/linux-apple` revision completes both local `os-coordinator` `range-diff` review and independent D195 review before pushing or tagging; applied cleanly on `rev8`.

## Problems and bottlenecks

- **M1 hardware asleep during the afternoon (`T1874`, `T2274`).** The M1 laptop has been offline since `04:40Z`, deferring bare-metal verification of `rev8`, `rouge-audio-dsp` idle wakeups, steady-state 5-workload power measurements, and the NVMe install until it wakes.
- **GitHub API rate-limit pressure from 3-second polling (`agents/ci.md`).** Replaced `gh run watch` with `os/tools/ci-wait` on Apple CI waits so long variant runs stay within the shared `<= 1 req/min` budget across all coordinators.
- **Cross-area token conservation pause.** `os-coordinator` and `kit-coordinator` are paused until further notice; Mac work continues independently without blocking on OS or Kit replies or invoking Claude reviews.

## Next

- Execute the `T1874` on-disk NVMe dual-boot install on the M1 laptop (`1.20261228.7974`), stage any captured `T601` ALS calibration, verify native NVMe boot (`rouge,stage2-seq == 1`, `boot-kbd-internal`, `stub-272`, `deep` S2R sleep), and run live `rouge-update` (`1.20261228.7974` -> `1.20261228.8253`) and `rouge-update back` to close `T1874` and `T1877` item 3.
- Run the `T2274` steady-state 5-workload `power-bench.py` baseline, signed-in dark-screen idle verification, and `rouge-audio-dsp` idle-wakeup check on `1.20261228.8253`, alongside `T2205`/`T2204` verification.
- Run the `rouge-hil.py` sweep to refresh `j313.json` and `SUPPORT.md` (`T615`), execute the single physical-presence hardware batch (`ext-display`, `touchid-lid-disable`, `mic-lid-disconnect`, `T449`, `T600`), and advance the remaining M1 cells (`T603` video packaging, `T598` Display P3, `T605`, `T604`).
