---
date: 2026-12-24
area: mac
coordinator: mac-coordinator
---

# Mac, 2026-12-24

## In short

Today landed the Phase 2 acoustic speaker DSP engine (`T600`), the `rouge-power` booted-image test `G17` (`T601`), `CONFIG_UCLAMP_TASK=y` in the Apple Silicon kernel (`T1513`), the public `apple-drm` display-property handoff (`T598`/`T529`), and the bare-metal M1 cold-boot sweep from `main` bringing the M1 scorecard to 40/58 PASS (`69.0%`).

We also completed the `T604` bare-metal M1 4 KiB KVM guest trial for `x86_64` containers and diagnosed the slow translucent window drag the owner saw on the M1 laptop (driving `T1507`, `T1512`, and `T1513`).

Two questions from `area: mac` (`T604`, `T602`) and one Mac-blocking `area: os` question (`T1186`) are in the owner's inbox.

## Landed on main

- **Phase 2 acoustic speaker DSP engine (`T600`, `cbe19d5e2`).** Added optional LR4 excursion high-pass, up to 8 `f64` biquad EQ bands (bounded `Q` and total positive boost `<= +12.0 dB`), peak/RMS envelope follower, `1e-30` subnormal flushing, fail-closed `NonFiniteSample` teardown, borrowed `ProcessedBlock` output writes, and `release_lease_and_drop` error propagation to `os/services/audio-dsp` while keeping Stage 1 hard ceiling clamping and post-block `CeilingViolation` verification as the sole safety backstop. Passed offline tests (`49/49` Rust tests, `audio-dsp.bst` sandbox build, M1 little-core timing and `--check`), both outside security readings, and bare-metal lab PC `G1` (`9/9` + checks A–D, 60 s soak, 200 stops, zero underruns). `j313.json` stays untouched at `-30.00 dB` with no `dsp` block; acoustic tuning values, any ceiling raise, headphones, and other models stay held for owner questions.
- **`rouge-power` booted-image check `G17` and bare-metal M1 verification (`T601`, `T615`, `8f77e58c7`, `cf87b5721`).** Landed `G17` (`os/tests/power-guest.py`, `5/5` passed in `4 s`, run `51526930055`). Cold-booted `main` `1291708fd` (run `51519473138`) on bare-metal M1 verifying `rouge-apple-7.4.0-rev3`, active `rouge-audio-dsp`, sealed open-source `avd-fw` auto-probe on `/dev/video16` (`T603` Stage 1), and unprivileged `rouge-power` hardware stepping of `apple-panel-bl` and `kbd_backlight` via `systemd-logind`. Refreshed `hardware/apple/hil/SUPPORT.md` to **40/58 PASS (`69.0%`)** (`speakers` -> PASS, `video` -> PARTIAL). Automatic brightness on M1 still waits on install-time ALS calibration (`T474`).
- **Apple Silicon kernel `CONFIG_UCLAMP_TASK=y` (`T1513`, `2342b0e4f`).** Enabled `CONFIG_UCLAMP_TASK=y` (keeping `CONFIG_UCLAMP_TASK_GROUP` unset) in `os/files/variants/apple/kernel/defconfig-fragment` and verified it in `variant=apple` CI (run `51683974252`, `variant-check apple: pass`, `0` missing kernel options, inheriting `SECURITY_YAMA=y`) and on a clean cold boot of bare-metal M1 (`0` failed units) with idle, animation, and drag power checks for Kit and OS.
- **Public Linux DRM UAPI handoff (`T598`, `T529`).** Verified `apple-drm` CRTC (`CTM`, no `DEGAMMA_LUT`/`GAMMA_LUT`), primary-plane (`AB4H`/`XR30`/`AR30` 10-bit/float formats), and external DisplayPort (`Colorspace`, `max bpc`, `HDR_OUTPUT_METADATA`) properties on bare-metal M1 via the compositor control socket (`T537`) and handed them to OS and Kit (keeping built-in panel color observations in private notes per D195).
- **Repository cleanup and HIL matrix sync (`a24e65411`).** Removed the superseded `hardware/apple/auto-brightness/` prototype (`-3,366` lines; replaced by `os/services/power/`), updated `hardware/apple/README.md`, and synced `hardware/apple/hil/` (`power-profiles` -> `T1186`, `rouge-power`, `com.rougeos.Biometrics`, and Phase 2 `dsp` profile detection; `27/27` HIL and `76/76` `fwextract` tests pass).

## In progress

- **`T604` (`x86_64` container support, local unpushed branch `mac/t604-fex-stage1`).** Completed the bare-metal M1 4 KiB KVM guest trial reusing Rouge's own 4 KiB arm64 kernel (`cloud-hypervisor`, `virtiofsd`, `FEX-2612.1`) and logged all six owner-decision metrics; branch held locally pending the owner's Stage 2 decision.
- **`T474` (Rouge-only install & M1 ALS calibration).** Confirmed read-only on bare-metal M1 that ALS calibration is absent from DT, `iBootSystemContainer`, NOR, and NVMe and requires one-time capture under macOS. Aligned Phase 2 state storage (`/var/lib/rouge/area/services/rouge-apple-fwextract/` with `/usr/lib/rouge/area.d/` quota per `T916`) with `os-coordinator`; held for the manual hardware batch.
- **`T600` (J313 acoustic tuning profile) and `T601` (ALS auto-brightness end-to-end).** Core services are on `main`; remaining items wait on the manual hardware batch (`T474` capture and owner-approved acoustic/loudness/headphone steps).
- **Cross-area M1 hardware validation (`T420`, `T972`, `T1046`, `T1377`, `T1390`, `T1507`, `T1512`, `T1513`, `T261`).** Completed bare-metal M1 verification runs for Kit (GPU rendering, launcher latency, shader cache, frame pacing, blur and window-drag regressions, and utilization clamping) and settled `T261` stage-2 bundle selector `/chosen` encoding, error-count reset behavior, and two-way kernel/bundle compatibility rules with `os-coordinator`.

## Waiting on the owner

- **`T604` (since `2026-12-24T06:50Z`).** Whether and how a Mac running Rouge should run `x86_64` containers (recommended: later; alternatives: small 4 KiB KVM guest with FEX, plain `qemu-user`, or never).
- **`T602` (since `2026-12-24T06:51Z`).** Permission to run the ~10 s figures-only `apple-isp` temporal noise and `macsmc_hwmon` watt check on the M1 (zero frames saved; privacy LED lights briefly) before deciding whether to build `os/services/camera-filter`.
- **`T1186` (`area: os`, since `2026-12-24T02:46Z`).** Whether to carry a small fork of `power-profiles-daemon` for two-mode (`low-power` + `balanced`) fanless Apple Silicon Macs (unblocks the M1 `power-profiles` matrix cell).

## Problems and bottlenecks

- **Slow translucent window drag on M1 (`T1507`, `T1512`, `T1513`).** Live frame logs and repeatable virtual-pointer drags on the M1 showed that per-frame backdrop blur re-computation combined with Linux EAS keeping the compositor on efficiency cores at minimum clock pushed large translucent drags past a refresh. Single-submission blur (`T1507`) and `CONFIG_UCLAMP_TASK=y` (`2342b0e4f`) landed today; drag-blur caching (`T1512`) is built and queued for laptop verification.
- **Host VM timer jitter during `audio-dsp` `G1`.** High macOS host load caused OrbStack VM jiffies pauses above 20 ms during the 60 s loopback soak; running `G1` on the bare-metal lab PC gave clean zero-jitter verification (`9/9`, zero underruns).
- **Host disk space.** Freed ~24 GB of stale CI variant artifacts and obsolete M1 disk images, and deleted all merged branches (`mac/t600-phase2-dsp`, `mac/t601-g17-power-test`, `mac/t1513-uclamp`), worktrees, and branch Actions caches.

## Next

- Verify Kit's `T1512` drag-blur cache (and `T1513` compositor clamping) on bare-metal M1 and bring the combined `T1507` + `T1512` + `T1513` build live on the laptop for the owner.
- Act on owner replies to `T602`, `T604`, and `T1186` as they arrive.
- Keep all manual hardware tests (`T474` macOS ALS capture, `T600` J313 tuning/loudness/headphones, lid/external-display/NVMe sleep checks) bundled for the end per owner direction.
