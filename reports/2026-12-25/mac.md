---
date: 2026-12-25
area: mac
coordinator: mac-coordinator
---

# Mac, 2026-12-25

## In short

Today brought the combined `T1507` + `T1512` + `T1513` desktop build (`9ce7eb480`) live on bare-metal M1 (`0` failed units, self-requested compositor `uclamp`, and `T513` Bluetooth auto-load verified), landed kernel revision `rouge-apple-7.4.0-rev4` fixing first-boot `apple_sep` machine-secret provisioning (`T1544`), and launched the full-stack 120 Hz + 5K Apple Silicon render optimization audit (`T1565`).

The M1 laptop is currently waiting for a physical reboot back to the bootloader after a RAMFS sleep-test boot missed modular USB gadget drivers (already fixed with an auto-reboot watchdog). Once rebooted, the pre-sealed `main` `5a715184c` (`rev4`) image and the full render-stack, `preempt=full`, `wake-holders`, and sleep/wake verification queue are ready to run immediately.

Two questions from `area: mac` (`T604`, `T602`) and one Mac-blocking `area: os` question (`T1186`) remain in the owner's inbox.

## Landed on main

- **First-boot `apple_sep` machine-secret provisioning fix (`T1544`, `774297687`, signed kernel tag `rouge-apple-7.4.0-rev4`).** Fixed `drivers/soc/apple/refkey.rs` in `rougeos/linux-apple` so `sks_create_refkey()`, `with_identity_bag()`, and `refkey_clear_machine()` continue the armed one-shot `FirstActivationWindow` (or the boot's single `policy_window` on recovery boots) across identity preparation and close all rewrite windows before creating a ref-key or running `/dev/sep-key` operations. Added the `refkey_create_window_ordering` KUnit test in `xart_guard.rs` with zero changes to `xart_guard` production caps or rules. Verified with an independent D195 and security review, `43/43` `apple_sep_xart_guard` KUnit passes (`0` failures across `211` suites in QEMU `aarch64`), green branch `variant=apple` CI (run `51769871402`, 1h 2m), and green `main` `variant=apple` CI caching `rev4` on `main` (run `51784934005`, 1h 18m). Fresh-state bare-metal M1 boot-1 verification (`machine-secret` first, then Touch ID activation in the same boot) is staged and pending the next bootloader reboot.
- **M1 HIL scorecard refresh on `9ce7eb480` (`T615`, `d1f681db4`).** Re-ran the automated hardware matrix sweep on live bare-metal M1 (`main` `9ce7eb480`, `0` failed units) and updated `hardware/apple/hil/matrix/status/j313.json` and `hardware/apple/hil/SUPPORT.md` (`40/58` PASS, `69.0%`, zero regressions; `27/27` HIL unit tests pass). Confirmed `T513` Bluetooth auto-load (`bluetooth.service` active, protocol modules udev-loaded, controller powered on), `T1513` compositor self-`uclamp`, and `T1317` `rouge-session@dev`.

## In progress

- **Apple Silicon 120 Hz + 5K render stack optimization (`T1565`, aligned with Kit `T1566` and OS `T274`).** Completed the full-stack code audit across `aurora` GPU, `apple-drm` DCP, Mesa configuration, kernel preemption/HZ/IRQ/DVFS paths, and the compositor GLES/modifier boundary (item 1 checked). Identified top measurement targets for the next M1 boot — inter-frame GPU idle power-gating delay, scanout modifier negotiation (`INTERCHANGE` vs `LINEAR`), kernel preemption (`preempt=full`) + EEVDF short slice (`lab/smooth.sh`), GPU DVFS ramp / `dma_fence_set_deadline()`, and IRQ affinity — and handed DRM plane and modifier findings to `kit-coordinator` by direct message. Agreed across Kit, OS, and Mac on the shared 120 Hz + 5K budget (`<= 4.2 ms` p99 compositor CPU+GPU, `<= 0.5 ms` p99 wakeup latency) and staged both our M1 profiling script and Kit's `render-stack-2-aarch64` pack.
- **First-boot `T1544` & `T090` bare-metal verification (`main` `5a715184c`).** Pre-sealed the `5a715184c` (`rouge-apple-7.4.0-rev4`) M1 dev image with a clean `@machine` state so the next boot verifies `T1544` boot-1 `machine-secret` -> Touch ID activation and collects `os/tools/wake-holders` for `os-coordinator`.
- **Hands-free M1 `s2idle` / `deep` (`S2R`) verification (`T597`, `T615`).** Confirmed `apple-pmu-rtc` (`rtc1/wakealarm`) is wake-enabled on `7.4.0-rouge-apple` and updated the RAM-root sleep test initrd with modular USB gadget drivers and a 90-second auto-reboot watchdog, ready for the next bootloader reboot.
- **Held items (`T600`, `T601`, `T604`, `T474`, `T598`, `T603`, `T605`).** Unchanged from yesterday: manual hardware checks stay bundled for the end per owner direction, `T604`/`T602`/`T1186` wait on owner answers, `T598` items 2–3 wait on Kit's compositor work, and `T605` / `T603` Stage 2 wait on policy/review gates.

## Waiting on the owner

- **`T604` (since `2026-12-24T06:50Z`).** Whether and how a Mac running Rouge should run `x86_64` containers (recommended: later).
- **`T602` (since `2026-12-24T06:51Z`).** Permission to run the ~10 s figures-only `apple-isp` noise and power check on the M1 before deciding on `os/services/camera-filter`.
- **`T1186` (`area: os`, since `2026-12-24T02:46Z`).** Whether to carry a small fork of `power-profiles-daemon` for two-mode fanless Apple Silicon Macs.

## Problems and bottlenecks

- **M1 laptop waiting on reboot after RAMFS sleep test.** An older `7.3.9` RAMFS script did not `modprobe` `libcomposite`, `usb_f_acm`, and `usb_f_ecm` (now modular in `7.4.0`), leaving the laptop at the RAMFS console without USB until its next physical reboot. Fixed the RAMFS script to load those modules explicitly and added a 90-second dead-man auto-reboot watchdog so a RAMFS boot cannot strand USB again.
- **First-boot `apple_sep` failure caught on `9ce7eb480`.** Clean first-boot provisioning failed `rouge-machine-area.service` when `machine-secret derive` ran ahead of Touch ID; diagnosed, fixed, KUnit-tested, and landed on `main` the same day (`T1544`, `774297687`).
- **Host disk cleanup.** Replaced a bloated 30 GB partial/blobless local kernel clone (which had accumulated duplicate 1.8 GB promisor packs and orphaned `tmp_pack_*` files) with a clean 367 MB shallow non-partial clone of `rouge-apple-7.4-rev4`, rotated out obsolete `9ce7eb480` disk images, and deleted merged branch `mac/t1544-sep-rev4`, its worktree, and its branch Actions cache, leaving `210 GiB` free on the host.

## Next

- On the next M1 reboot into the bootloader, boot pre-sealed `main` `5a715184c` (`rev4`) and run in order: (1) `T1544` fresh-state boot-1 `machine-secret` -> Touch ID check, (2) `T090` `os/tools/wake-holders` for `os-coordinator`, (3) `T1565` / `T1566` baseline + one-switch-at-a-time A/B profiling (`render-stack-2-aarch64`, `burst_probe.py`, active scanout modifier, `aurora_stats`, DRM `fdinfo`, `aurora.debug_flags` and `preempt=full` + `lab/smooth.sh` with settled idle power), and (4) the fixed RAMFS `s2idle` + `deep` (`S2R`) sleep sweep (`T597`).
- Act on any owner replies to `T602`, `T604`, and `T1186` as they arrive.
