---
date: 2026-12-26
area: mac
coordinator: mac-coordinator
---

# Mac, 2026-12-26

## In short

Today we landed M1 laptop GPU device-tree tuning (`rouge-apple-7.4.0-rev5`, `a03ecab85`) and verified it live on pristine `main` (`628089d7e`) for the 120 Hz + 5K render-stack mandate (`T1565`), landed read-only `/run` hardening across all four Apple variant systemd units (`30cf44e5c`, `T1692`) and verified them live on bare-metal M1 (`51986516797`), verified `T1620` (`rouge-power-modes`) live on bare-metal M1 (`0fac40097`, flipping `power-profiles` to PASS -> `43/58`, `74.1%`), verified the genuine `30cf44e5c -> 0fac40097 -> rouge-update back` update and rollback cycle on our 16 KiB Apple variant under QEMU HVF UEFI, recorded `D301` (`T604`), verified our shipped `apple-isp` per-machine tuning pipeline (`T602`), and closed the Aurora Beta kernel rebase verification (`T597`).

We also completed bare-metal M1 verifications and readings across areas for `os-coordinator` (`T090`, `T1588`, `T1620`) and `kit-coordinator` (`T1591`, `T1590`, `T1660`, `T1729`, `T1753`, and `T598` live `panel_geometry` UAPI).

No questions from `area: mac` are waiting in the owner's inbox today.

## Landed on main

- **M1 laptop GPU device-tree tuning (`T1565`, `a03ecab85`).** Pushed signed kernel revision `rouge-apple-7.4.0-rev5` (`21e3071a55`) setting `apple,perf-base-pstate` and `apple,idle-off-delay-ms` on `t8103-j293.dts` and `t8103-j313.dts` only, pinned `os/elements/variants/apple/kernel.bst`, passed `variant=apple` CI green (`51965105363`), cached on `main` (`51976227644`), and verified live on pristine `main` (`628089d7e`) on bare-metal M1 with zero missed frames at both internal and 5K 120 Hz paced uncached blur and unchanged idle power.
- **Apple variant unit hardening (`T1692`, `30cf44e5c`).** Added `ReadOnlyPaths=/run` to `rouge-apple-fwextract`, `rouge-apple-fwextract-isp`, `rouge-apple-wireless-load`, and `rouge-apple-biometrics`, passed warm `variant=apple` CI (`51983591843`) and `main` `variant=apple` CI (`51986516797`, `18.1 min`), and verified all four units live on bare-metal M1 (`wld0`, `hci0`, and biometrics socket/service healthy, zero failed units).
- **Decision record `D301` (`T604`, `62631a524`).** Recorded the owner's choice to run ARM containers only on Apple Silicon for now and revisit the small 4 KiB KVM + FEX virtual machine when `x86_64` containers on Macs are used in earnest; indexed in `specs/open-questions.md`.
- **Aurora Beta kernel rebase bare-metal verification closed (`T597`, `done`).** Completed cold-boot Apple Silicon SEP LUKS2 unlock and deterministic `machine-secret derive`, `eDP-1` scaling at `1.75` and `2.0` with zero `apple-drm` cursor or IOMMU faults, and three consecutive RAMFS `s2idle` suspend/wake cycles (`apple-pmu-rtc` wakealarm). Deep S2R and hibernation remain tracked under `T605` (on-disk `aura` Stage 1 handoff).
- **M1 HIL scorecard updated to `43/58` PASS (`74.1%`) (`T615`, `T602`, `T1620`, `76b37ef1e`, `5669c24cc`).** Updated `hardware/apple/hil/rouge-hil.py` (and unit tests, 27/27 passing) to recognize `rouge-apple-fwextract-isp.service` with staged ISP tuning files (`webcam-pipeline` -> PASS) and `rouge-power-modes.service` with `/sys/class/platform-profile/platform-profile-*/profile` (`power-profiles` -> PASS after verifying `power-saver -> low-power` and `balanced -> balanced` live on `0fac40097`, closing `T1186` and the laptop's half of `T1620`). Refreshed `j313.json` and regenerated `hardware/apple/hil/SUPPORT.md` (`43/58` PASS, `74.1%`, zero regressions).
- **Apple 16 KiB variant ordinary update and start-back verified (`30cf44e5c -> 0fac40097 -> rouge-update back`).** Exercised the genuine two-image update and rollback cycle on `7.4.0-rouge-apple` (`16384`-byte pages) under QEMU HVF UEFI (`edk2` + `systemd-boot` + `swtpm`), confirming `@machine` room reservation, update staging, `systemd-boot` handoff into `0fac40097`, and clean `rouge-update back` with `set_aside` recorded. Also fixed `hardware/apple/sep/src/machine_secret.rs` so ACPI VMs without a DeviceTree fall through to `tpm2` (exit `1`) instead of failing closed (`exit 2`).

## In progress

- **Apple Silicon 120 Hz + 5K render stack (`T1565`, aligned with Kit and OS).**
  - Ran bare-metal M1 readings for Kit's `T1591`, `T1590`, `T1660` (16 KiB arm64 web view), `T1729` (compositor fence removal — faster in all seven scenes with byte-identical output on M1, landed in Kit's 31st build), and `T1753` (15/15 GPU-backed `dmabuf` window scenes measured cleanly with zero crashes) and returned all private readings directly to Kit.
  - Kept the standalone `apple-drm` deadline-delivery fix (`apple_crtc_next_vblank_start`, `c6faa072a3`) reviewed and parked locally until paired with a deadline consumer; dropped the `OpGuard` power-hold prototype after bare-metal testing showed it did not prevent firmware power-gating.
- **Cross-area readiness and bare-metal M1 verifications.**
  - Verified `T090` `os/tools/wake-holders` (`not listed: 0`, exit `0`) and `T1588` / `T274` `lab/smooth.sh` with zero hand-set switches, closing `T1588` with `os-coordinator`.
  - Confirmed `T1620` (`rouge-power-modes`) needs zero Apple-specific drop-in because `apple-clpc` already exposes `/sys/class/platform-profile/platform-profile-0`; ready to verify on M1 as soon as `T1620` lands on `main`.
  - Verified `T598` live `panel_geometry` sysfs attributes on `7.4.0-rouge-apple` and handed exact UAPI details to `kit-coordinator`.
  - Audited `apple-drm` early framebuffer preservation for `T217` (catching inherited `CONFIG_LOGO=y`, disabled globally by `os-coordinator`), reviewed `rouge-install` for `T474`, and checked `T605` ANE idle power (zero idle cost while the driver stays off pending a concrete consumer).
  - `T603` Stage 2 readiness work is in progress (the decoder's driver is made ready for apps, coordinated with `os-coordinator`).
- **USB speaker verification queued (`T1615`).** Created task `T1615` for the owner's request to verify USB speaker hotplug, smooth volume scaling, mute/unmute, and HID buttons on Apple Silicon during the manual hardware test phase.
- **Held items (`T600`, `T601`, `T602`, `T474`, `T598`, `T605`).** Manual hardware tests stay bundled for the end per owner direction; `T602` relies on the shipped ISP tuning files; `T601` ALS calibration waits on `T474`; `T605` ANE waits on a concrete consumer and access policy; `T598` waits on Kit's compositor integration.

## Decided

- **`D301` (`T604`, owner, 2026-12-26).** ARM containers only on Apple Silicon for now; revisit the small 4 KiB KVM + FEX virtual machine later when `x86_64` containers on Macs are used in earnest.
- **Webcam denoising (`T602`, owner Gate 1 authorization + `os-coordinator` ruling).** Rely on the shipped per-machine `apple-isp` tuning files (`rouge-apple-fwextract-isp.service`) for now and hold any extra CPU temporal filter behind `T1565` unless the owner finds the picture noisy.
- **M1 laptop GPU device-tree policy (`T1565`, `os-coordinator` ruling).** Apply `apple,perf-base-pstate` and `apple,idle-off-delay-ms` to `t8103` laptops only (`t8103-j293.dts`, `t8103-j313.dts`) using values already shipped in tree for sibling boards; leave M2 models untouched until measured.

## Problems and bottlenecks

- **Shared local build machine memory pressure.** Heavy host swap pressure slowed local image sealing earlier in the day; once queued cleanly through `build/locks/heavy` and after clearing stale tmpfs `/tmp` folders and retiring obsolete disk images (~47 GB reclaimed across the day, ~297 GB free), local sealing dropped to ~3 minutes.
- **Bootloader TTY exit hang during multi-boot test loops.** Bounded `linux.py` with a 45-second timeout in our M1 boot harnesses so automated multi-boot suites never wedge.
- **Direct-Linux USB-NBD dev harness lacks UEFI runtime.** `rouge-update` / `bootc status` requires UEFI (`LoaderDevicePartUUID`), so update + start-back verification runs on our Apple 16 KiB image under QEMU HVF UEFI (`edk2` + `systemd-boot` + `swtpm`) until our on-disk U-Boot/UEFI chain (`T474`) is installed on M1.

## Next

- Stand by for Kit's `T1590` shared-blur follow-up pack and `T1660` follow-up reading, `T598` compositor screen-shape/P3 integration, `os-coordinator`'s fifth joint branch landing (to clean up our local `mac/power-listen-conn` worktree), and the owner's decision on `T603` Stage 2.
- Pin the `hardware/apple/sep/src/machine_secret.rs` ACPI probe fix in `os/elements/variants/apple/machine-secret.bst` on the next Apple variant branch.
