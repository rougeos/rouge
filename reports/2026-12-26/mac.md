---
date: 2026-12-26
area: mac
coordinator: mac-coordinator
---

# Mac, 2026-12-26

## In short

Today we recorded the owner's `D301` decision deferring `x86_64` containers on Apple Silicon (`T604`), verified our shipped `apple-isp` per-machine tuning pipeline on bare-metal M1 (`T602`), closed the Aurora Beta kernel rebase verification (`T597`) on pristine `main` (`ac609ba48`), and verified both `T090` (`os/tools/wake-holders` clean) and `T1588` (`lab/smooth.sh` with zero hand-set switches) for `os-coordinator`.

For the 120 Hz + 5K render-stack mandate (`T1565`), we ran Kit's `T1591` and `T1590` bare-metal M1 trials, completed a symmetric bare-metal confirmation and thermal-soak pass for M1 laptop GPU device-tree settings, and pushed signed kernel revision `rouge-apple-7.4.0-rev5` (`21e3071a55`) after independent and `os-coordinator` review.

No questions from `area: mac` are waiting in the owner's inbox today.

## Landed on main

- **Decision record `D301` (`T604`, `62631a524`).** Recorded the owner's choice to run ARM containers only on Apple Silicon for now and revisit the small 4 KiB KVM + FEX virtual machine when `x86_64` containers on Macs are used in earnest; indexed in `specs/open-questions.md` and retired the temporary Stage 1 worktree while keeping the local trial branch intact.
- **Aurora Beta kernel rebase bare-metal verification closed (`T597`, `done`).** Completed the final bare-metal M1 checks on pristine `main` (`ac609ba48`, `7.4.0-rouge-apple`, `0` failed units): verified `rouge-machine-area` cold-boot LUKS2 unlock and deterministic `machine-secret derive` via Apple Silicon SEP, verified `eDP-1` scaling at `1.75` and back to `2.0` with zero `apple-drm` cursor or IOMMU faults, and verified three consecutive RAMFS `s2idle` suspend/wake cycles (`apple-pmu-rtc` wakealarm). Deep S2R and hibernation remain tracked under `T605` (on-disk `aura` Stage 1 handoff).
- **M1 HIL scorecard and `webcam_pipeline` probe updated (`T615`, `T602`).** Updated `hardware/apple/hil/rouge-hil.py` (with unit tests in `test_rouge_hil.py`) to recognize `rouge-apple-fwextract-isp.service` with staged per-machine ISP tuning files as the shipped denoised webcam pipeline on M1, refreshed `j313.json` to `ac609ba48`, and regenerated `hardware/apple/hil/SUPPORT.md` (`42/58` PASS, `72.4%`, zero regressions).

## In progress

- **Apple Silicon 120 Hz + 5K render stack optimization (`T1565`, aligned with Kit and OS).**
  - Pushed signed single-commit branch `rouge-apple-7.4-rev5` (`21e3071a55`) and signed tag `rouge-apple-7.4.0-rev5` to `rougeos/linux-apple` after independent D195/DTS review and `os-coordinator` pre-push review, setting `apple,perf-base-pstate` and `apple,idle-off-delay-ms` on `t8103-j293.dts` and `t8103-j313.dts` only (no voltages, tables, or limits touched).
  - Staged local unpushed pin branch `mac/kernel-rev5` (`7be15d1c9`, `os/elements/variants/apple/kernel.bst` only), held until `os-coordinator` confirms `main`'s `T217` kernel build is cached.
  - Kept the standalone `apple-drm` deadline-delivery fix (`apple_crtc_next_vblank_start`, `c6faa072a3`) reviewed and parked locally until paired with a deadline consumer; dropped the `OpGuard` power-hold prototype after bare-metal M1 testing showed it did not prevent firmware power-gating.
  - Completed bare-metal M1 trials for Kit's `T1591` (landed in Kit's 27th build) and `T1590` (shared blur) and shared results directly with Kit and OS.
- **Cross-area bare-metal M1 verifications completed on pristine `main` (`ac609ba48`).**
  - Verified `T090` `os/tools/wake-holders` (`not listed: 0`, exit `0`) and `T1588` / `T274` `lab/smooth.sh` with zero hand-set switches (`preempt=full` and short slice active from the sealed image), closing `T1588` with `os-coordinator`.
  - Audited `apple-drm` early framebuffer preservation for `T217` and caught inherited `CONFIG_LOGO=y`, which `os-coordinator` disabled globally in `linux.bst`.
  - Reviewed `rouge-install` on `base/installer-stick` for Apple Silicon given-partition constraints (`T474`) and recorded OS decisions `D426` (encrypted-swap placeholder partition) and `D425` (EFI boot-failure screen) on `T474`.
- **USB speaker verification queued (`T1615`).** Created task `T1615` for the owner's request to verify USB speaker hotplug, smooth volume scaling, mute/unmute, and HID buttons on Apple Silicon during the manual hardware test phase.
- **Held items (`T600`, `T601`, `T602`, `T603`, `T474`, `T598`, `T605`).** Manual hardware tests stay bundled for the end per owner direction; `T602` relies on the shipped ISP tuning files and holds any extra CPU filter behind `T1565`; `T601` ALS calibration waits on `T474`; `T603` Stage 2 and `T605` ANE wait on their access-control/policy gates; `T598` waits on Kit's compositor integration.

## Decided

- **`D301` (`T604`, owner, 2026-12-26).** ARM containers only on Apple Silicon for now; revisit the small 4 KiB KVM + FEX virtual machine later when `x86_64` containers on Macs are used in earnest.
- **Webcam denoising (`T602`, owner Gate 1 authorization + `os-coordinator` ruling).** Rely on the shipped per-machine `apple-isp` tuning files (`rouge-apple-fwextract-isp.service`) for now and hold any extra CPU temporal filter behind `T1565` unless the owner finds the picture noisy.
- **M1 laptop GPU device-tree policy (`T1565`, `os-coordinator` ruling).** Apply `apple,perf-base-pstate` and `apple,idle-off-delay-ms` to `t8103` laptops only (`t8103-j293.dts`, `t8103-j313.dts`) using values already shipped in tree for sibling boards; leave M2 models untouched until measured.

## Problems and bottlenecks

- **Shared local build machine memory pressure.** Heavy host swap pressure slowed local image sealing (`ac609ba48` took ~27 min once queued cleanly through `build/locks/heavy`). Cleaned 4.0 GB of stale Mac folders from `rouge-base`'s tmpfs `/tmp` and retired obsolete `5a715184c` disk images and download archives (~27 GB host disk freed).
- **Bootloader TTY exit hang during multi-boot test loops.** `linux.py` occasionally stalled closing TTY mode after launching the kernel cleanly to SSH; bounded `linux.py` with a 45-second timeout in both M1 boot harnesses so automated multi-boot suites never wedge.

## Next

- Push `mac/kernel-rev5` (`os/elements/variants/apple/kernel.bst` -> `rouge-apple-7.4.0-rev5`) as soon as `os-coordinator` confirms `main`'s `T217` kernel build is cached, verify green `variant=apple` CI, and re-verify `T1565` (plus Kit's 27th/28th render-stack builds) on bare-metal M1 once landed.
- Coordinate with `os-coordinator` and `kit-coordinator` on the remaining non-manual M1 scorecard items (`T600` speaker check when the owner replies, `T598` compositor screen-shape/P3 integration, and `T1620` power modes).
