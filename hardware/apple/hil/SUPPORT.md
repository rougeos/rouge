# Rouge Apple Silicon Hardware Support Scorecard

Generated deterministically from `hardware/apple/hil/matrix/` via `python3 -I hardware/apple/hil/rouge-hil.py render-support`.
Do not edit manually.

## Board Scorecard

| Board | SoC | Target Pin | Support Progress | Pass / Applicable | Partial | Fail | Untested |
| --- | --- | --- | --- | ---: | ---: | ---: | ---: |
| `j313` — MacBook Air 13" (M1) | M1 | `7.4.0-rouge-apple` (`cee5fa24`) | `[###########---------]` 56.9% | 33 / 58 | 5 | 2 | 18 |
| `j813` — MacBook Air 13" (M5) | M5 | _unpinned_ | `[--------------------]` 0.0% | 0 / 69 | 0 | 0 | 69 |

## Category Breakdown

| Category | `j313` (M1) | `j813` (M5) |
| --- | ---: | ---: |
| Boot & Firmware | 3/6 (50%) | 0/6 (0%) |
| Display | 1/3 (33%) | 0/4 (0%) |
| GPU & Graphics | 1/3 (33%) | 0/5 (0%) |
| Networking | 2/3 (67%) | 0/5 (0%) |
| Storage & I/O | 4/4 (100%) | 0/4 (0%) |
| Input | 2/4 (50%) | 0/4 (0%) |
| Power & Thermal | 2/8 (25%) | 0/9 (0%) |
| Security & SEP | 5/6 (83%) | 0/6 (0%) |
| Audio | 2/5 (40%) | 0/5 (0%) |
| Camera & Media | 6/8 (75%) | 0/11 (0%) |
| SoC & Compute | 5/8 (62%) | 0/10 (0%) |

## Feature Matrix

### Boot & Firmware

| Feature | ID | Probe | `j313` (M1) | `j813` (M5) |
| --- | --- | --- | --- | --- |
| EL2 Linux Boot | `boot` | `boot` | PASS | UNTESTED (T605) |
| Bootloader Internal Keyboard | `boot-kbd-internal` | manual | UNTESTED | UNTESTED (T605) |
| NVRAM Access | `nvram` | `nvram` | PASS | UNTESTED (T605) |
| Clean Reboot & Shutdown | `reboot` | manual | PASS | UNTESTED (T605) |
| Bootloader Stub Compatibility (272) | `stub-272` | manual | UNTESTED (T605) | UNTESTED (T605) |
| Standalone Rouge-Only Install & Firmware Updates | `rouge-only-install` | manual | UNTESTED (T474) | UNTESTED (T474) |

### Display

| Feature | ID | Probe | `j313` (M1) | `j813` (M5) |
| --- | --- | --- | --- | --- |
| Internal Panel & Backlight | `display` | `display` | PASS | UNTESTED (T605) |
| Display P3 Wide-Gamut Color Pipeline | `display-p3` | `display_p3` | UNTESTED (T598) | UNTESTED (T598) |
| External Display Output | `ext-display` | `ext_display` | UNTESTED | UNTESTED (T605) |
| Display Notch & Corner Geometry | `notch` | `notch` | N/A | UNTESTED (T598) |

### GPU & Graphics

| Feature | ID | Probe | `j313` (M1) | `j813` (M5) |
| --- | --- | --- | --- | --- |
| 3D GPU Acceleration (GL / Vulkan) | `gpu` | `gpu` | PASS | UNTESTED (T599) |
| GPU Graphics & Compute Benchmark | `bench-gpu` | manual | UNTESTED (T599) | UNTESTED (T599) |
| GPU Ray Tracing & Mesh Shaders | `gpu-rt-mesh` | `gpu_rt_mesh` | N/A | UNTESTED (T599) |
| GPU Neural Accelerators | `gpu-neural` | `gpu_neural` | N/A | UNTESTED (T599) |
| Sandboxed Flatpak Hardware GPU Acceleration | `flatpak-gpu` | manual | UNTESTED (T599) | UNTESTED (T599) |

### Networking

| Feature | ID | Probe | `j313` (M1) | `j813` (M5) |
| --- | --- | --- | --- | --- |
| Wi-Fi (brcmfmac + Per-Machine Firmware) | `wifi` | `wifi` | PASS | UNTESTED (T462) |
| Wi-Fi 7 (802.11be) | `wifi7` | `wifi7` | N/A | UNTESTED (T462) |
| Bluetooth HCI | `bluetooth` | `bluetooth` | PASS | UNTESTED (T462) |
| Thread / IEEE 802.15.4 Radio | `thread` | `thread` | N/A | UNTESTED (T597) |
| Apple Wireless Direct Link (AWDL) | `awdl` | `awdl` | UNTESTED (T597) | UNTESTED (T597) |

### Storage & I/O

| Feature | ID | Probe | `j313` (M1) | `j813` (M5) |
| --- | --- | --- | --- | --- |
| Internal NVMe Storage | `nvme` | `nvme` | PASS | UNTESTED (T605) |
| USB Host Controllers | `usb` | `usb` | PASS | UNTESTED (T605) |
| USB-C Power Delivery | `usb-pd` | `usb_pd` | PASS | UNTESTED (T597) |
| Thunderbolt / USB4 Domains & P2P | `tb-p2p` | `tb_p2p` | PASS | UNTESTED (T605) |

### Input

| Feature | ID | Probe | `j313` (M1) | `j813` (M5) |
| --- | --- | --- | --- | --- |
| Internal Keyboard & Multitouch Trackpad | `input` | `input` | PASS | UNTESTED (T605) |
| Keyboard Backlight Hardware (LED) | `kbd-backlight` | `kbd_backlight` | PASS | UNTESTED (T601) |
| ALS Auto-Brightness & Keyboard Light Service | `auto-brightness` | `auto_brightness` | UNTESTED (T601) | UNTESTED (T601) |
| Trackpad Force Click Haptics & Palm Rejection | `haptics-palm` | `haptics_palm` | UNTESTED (T478) | UNTESTED (T478) |

### Power & Thermal

| Feature | ID | Probe | `j313` (M1) | `j813` (M5) |
| --- | --- | --- | --- | --- |
| Battery Telemetry & Charging | `battery` | `battery` | PASS | UNTESTED (T605) |
| MagSafe 3 Charging & Status LED | `magsafe` | `magsafe` | N/A | UNTESTED (T597) |
| SMC Sensors & Thermal Telemetry | `smc` | `smc` | PASS | UNTESTED (T605) |
| Power Profiles & Thermal Policy | `power-profiles` | `power_profiles` | PARTIAL (T597) | UNTESTED (T597) |
| AOP Ambient Light & Inertial Sensors | `sensors-aop` | `sensors_aop` | PARTIAL (T601) | UNTESTED (T601) |
| Idle Power Telemetry & SoC Low-Power States | `idle-power` | `idle_power` | UNTESTED (T597) | UNTESTED (T597) |
| Suspend-to-Idle (s2idle) | `s2idle` | `s2idle` | PARTIAL (T597) | UNTESTED (T597) |
| Deep Suspend-to-RAM (S2R) | `deep-sleep` | `deep_sleep` | PARTIAL (T597) | UNTESTED (T597) |
| Hibernation (Suspend-to-Disk) | `hibernation` | `hibernation` | UNTESTED (T597) | UNTESTED (T597) |

### Security & SEP

| Feature | ID | Probe | `j313` (M1) | `j813` (M5) |
| --- | --- | --- | --- | --- |
| Secure Enclave Processor (Keystore & HWRNG) | `sep` | `sep` | PASS | UNTESTED (T605) |
| Touch ID Sensor & Biometrics Service | `touchid-internal` | `touchid_internal` | PASS | UNTESTED (T463) |
| Touch ID Disabled While Lid Closed | `touchid-lid-disable` | manual | UNTESTED (T463) | UNTESTED (T463) |
| NFC / Secure Element (Stockholm SPMI) | `nfc` | `nfc` | PASS | UNTESTED (T597) |
| Verified Boot Chain & Integrity | `secure-boot` | `secure_boot` | PASS | UNTESTED (T605) |
| Kernel Lockdown, Module Signing & Zero Taint | `device-security` | `device_security` | PASS | UNTESTED (T605) |

### Audio

| Feature | ID | Probe | `j313` (M1) | `j813` (M5) |
| --- | --- | --- | --- | --- |
| Built-in Speakers & Protection DSP | `speakers` | `speakers` | PARTIAL (T600) | UNTESTED (T600) |
| Per-Machine Acoustic Speaker DSP Tuning (Phase 2) | `speaker-dsp-tuning` | `speaker_dsp_tuning` | UNTESTED (T600) | UNTESTED (T600) |
| 3.5 mm Headphone Jack & Detection | `headphones` | `headphones` | PASS | UNTESTED (T605) |
| Built-in Microphone Array | `mics` | `mics` | PASS | UNTESTED (T605) |
| Hardware Microphone Lid-Close Disconnect | `mic-lid-disconnect` | manual | UNTESTED | UNTESTED (T605) |

### Camera & Media

| Feature | ID | Probe | `j313` (M1) | `j813` (M5) |
| --- | --- | --- | --- | --- |
| Built-in Camera ISP (V4L2) | `camera` | `camera` | PASS | UNTESTED (T602) |
| Denoised Webcam Pipeline (ISP -> PipeWire) | `webcam-pipeline` | `webcam_pipeline` | UNTESTED (T602) | UNTESTED (T602) |
| Hardware Camera Privacy LED | `cam-privacy-led` | `cam_privacy_led` | PASS | UNTESTED (T598) |
| Hardware Capture Privacy Overlay | `capture-privacy-overlay` | `capture_privacy_overlay` | PASS | UNTESTED (T598) |
| Center Stage Camera Framing | `center-stage` | `center_stage` | N/A | UNTESTED (T602) |
| Hardware Video Decode (H.264 / HEVC / VP9) | `video` | `video` | FAIL (T603) | UNTESTED (T603) |
| Hardware Video Encode | `video-enc` | `video_enc` | PASS | UNTESTED (T603) |
| Hardware AV1 Decode | `av1` | `av1` | N/A | UNTESTED (T603) |
| Hardware ProRes Media Engine | `prores` | `prores` | N/A | UNTESTED (T603) |
| Hardware JPEG Codec | `jpeg` | `jpeg` | PASS | UNTESTED (T603) |
| Hardware Image Scaler (V4L2 M2M) | `scaler` | `scaler` | PASS | UNTESTED (T602) |

### SoC & Compute

| Feature | ID | Probe | `j313` (M1) | `j813` (M5) |
| --- | --- | --- | --- | --- |
| CPU Topology & Hybrid Core Enumeration | `cpu-info` | `cpu_info` | PASS | UNTESTED (T605) |
| CPU Frequency Scaling (DVFS) | `cpufreq` | `cpufreq` | PASS | UNTESTED (T605) |
| CPU Idle States | `cpuidle` | `cpuidle` | PASS | UNTESTED (T605) |
| Hardware Performance Counters (PMU) | `perf-pmu` | `perf_pmu` | PASS | UNTESTED (T605) |
| Hardware AES Crypto Engine | `crypto-aes` | `crypto_aes` | PASS | UNTESTED (T605) |
| CPU Compute Benchmark & Thermal Stability | `bench-cpu` | manual | UNTESTED | UNTESTED (T605) |
| Apple Neural Engine (ANE) | `ane` | `ane` | FAIL (T605) | UNTESTED (T605) |
| ARMv8.5 Memory Tagging Extension (MTE) | `mte` | `mte` | N/A | UNTESTED (T597) |
| ARM Scalable Matrix Extension (SME) | `sme` | `sme` | N/A | UNTESTED (T597) |
| x86_64 Compatibility (Kernel user4k + FEX) | `x86-compat` | `x86_compat` | UNTESTED (T604) | UNTESTED (T604) |

## Open Gaps & Task Mapping

### `j313` — MacBook Air 13" (M1) (25 remaining)

| Feature | State | Task | Evidence |
| --- | --- | --- | --- |
| `ane` | FAIL | T605 | no Apple Neural Engine accel/platform device found |
| `auto-brightness` | UNTESTED | T601 | Pending bare-metal M1 sweep. |
| `awdl` | UNTESTED | T597 | Pending bare-metal M1 sweep. |
| `bench-cpu` | UNTESTED | — | Pending manual bare-metal M1 CPU benchmark. |
| `bench-gpu` | UNTESTED | T599 | Pending manual bare-metal M1 GPU benchmark. |
| `boot-kbd-internal` | UNTESTED | — | Pending manual bootloader keyboard check. |
| `deep-sleep` | PARTIAL | T597 | mem_sleep=s2idle [deep], suspend_success=0 — advertised in mem_sleep, no verified wake cycle on this boot |
| `display-p3` | UNTESTED | T598 | Pending bare-metal M1 sweep. |
| `ext-display` | UNTESTED | — | 2 external DRM connector(s) present, none currently connected |
| `flatpak-gpu` | UNTESTED | T599 | Pending manual Flatpak hardware GPU acceleration check. |
| `haptics-palm` | UNTESTED | T478 | Pending bare-metal M1 sweep. |
| `hibernation` | UNTESTED | T597 | Pending bare-metal M1 sweep. |
| `idle-power` | UNTESTED | T597 | Pending bare-metal M1 sweep. |
| `mic-lid-disconnect` | UNTESTED | — | Pending manual lid-close microphone check. |
| `power-profiles` | PARTIAL | T597 | cpufreq governors only (ondemand, userspace, performance, schedutil), no profile daemon |
| `rouge-only-install` | UNTESTED | T474 | Pending manual standalone Rouge-only install and firmware update check. |
| `s2idle` | PARTIAL | T597 | mem_sleep=s2idle [deep], suspend_success=0 — advertised in mem_sleep, no verified wake cycle on this boot |
| `sensors-aop` | PARTIAL | T601 | iio device present (aop-sensors-als) but channels unreadable/ENODATA — calibration missing |
| `speaker-dsp-tuning` | UNTESTED | T600 | Pending bare-metal M1 sweep. |
| `speakers` | PARTIAL | T600 | card=1 [AppleJ313      ]: macaudio - MacBook Air J313, rouge-audio-dsp inactive |
| `stub-272` | UNTESTED | T605 | Pending manual bootloader stub check. |
| `touchid-lid-disable` | UNTESTED | T463 | Pending manual lid-close Touch ID check. |
| `video` | FAIL | T603 | no V4L2 hardware video decoder device found |
| `webcam-pipeline` | UNTESTED | T602 | Pending bare-metal M1 sweep. |
| `x86-compat` | UNTESTED | T604 | Pending bare-metal M1 sweep. |

### `j813` — MacBook Air 13" (M5) (69 remaining)

| Feature | State | Task | Evidence |
| --- | --- | --- | --- |
| `ane` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `auto-brightness` | UNTESTED | T601 | Pending M5 bare-metal bring-up sweep. |
| `av1` | UNTESTED | T603 | Pending M5 bare-metal bring-up sweep. |
| `awdl` | UNTESTED | T597 | Pending M5 bare-metal bring-up sweep. |
| `battery` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `bench-cpu` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `bench-gpu` | UNTESTED | T599 | Pending M5 bare-metal bring-up sweep. |
| `bluetooth` | UNTESTED | T462 | Pending M5 bare-metal bring-up sweep. |
| `boot` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `boot-kbd-internal` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `cam-privacy-led` | UNTESTED | T598 | Pending M5 bare-metal bring-up sweep. |
| `camera` | UNTESTED | T602 | Pending M5 bare-metal bring-up sweep. |
| `capture-privacy-overlay` | UNTESTED | T598 | Pending M5 bare-metal bring-up sweep. |
| `center-stage` | UNTESTED | T602 | Pending M5 bare-metal bring-up sweep. |
| `cpu-info` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `cpufreq` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `cpuidle` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `crypto-aes` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `deep-sleep` | UNTESTED | T597 | Pending M5 bare-metal bring-up sweep. |
| `device-security` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `display` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `display-p3` | UNTESTED | T598 | Pending M5 bare-metal bring-up sweep. |
| `ext-display` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `flatpak-gpu` | UNTESTED | T599 | Pending M5 bare-metal bring-up sweep. |
| `gpu` | UNTESTED | T599 | Pending M5 bare-metal bring-up sweep. |
| `gpu-neural` | UNTESTED | T599 | Pending M5 bare-metal bring-up sweep. |
| `gpu-rt-mesh` | UNTESTED | T599 | Pending M5 bare-metal bring-up sweep. |
| `haptics-palm` | UNTESTED | T478 | Pending M5 bare-metal bring-up sweep. |
| `headphones` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `hibernation` | UNTESTED | T597 | Pending M5 bare-metal bring-up sweep. |
| `idle-power` | UNTESTED | T597 | Pending M5 bare-metal bring-up sweep. |
| `input` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `jpeg` | UNTESTED | T603 | Pending M5 bare-metal bring-up sweep. |
| `kbd-backlight` | UNTESTED | T601 | Pending M5 bare-metal bring-up sweep. |
| `magsafe` | UNTESTED | T597 | Pending M5 bare-metal bring-up sweep. |
| `mic-lid-disconnect` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `mics` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `mte` | UNTESTED | T597 | Pending M5 bare-metal bring-up sweep. |
| `nfc` | UNTESTED | T597 | Pending M5 bare-metal bring-up sweep. |
| `notch` | UNTESTED | T598 | Pending M5 bare-metal bring-up sweep. |
| `nvme` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `nvram` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `perf-pmu` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `power-profiles` | UNTESTED | T597 | Pending M5 bare-metal bring-up sweep. |
| `prores` | UNTESTED | T603 | Pending M5 bare-metal bring-up sweep. |
| `reboot` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `rouge-only-install` | UNTESTED | T474 | Pending M5 bare-metal bring-up sweep. |
| `s2idle` | UNTESTED | T597 | Pending M5 bare-metal bring-up sweep. |
| `scaler` | UNTESTED | T602 | Pending M5 bare-metal bring-up sweep. |
| `secure-boot` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `sensors-aop` | UNTESTED | T601 | Pending M5 bare-metal bring-up sweep. |
| `sep` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `smc` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `sme` | UNTESTED | T597 | Pending M5 bare-metal bring-up sweep. |
| `speaker-dsp-tuning` | UNTESTED | T600 | Pending M5 bare-metal bring-up sweep. |
| `speakers` | UNTESTED | T600 | Pending M5 bare-metal bring-up sweep. |
| `stub-272` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `tb-p2p` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `thread` | UNTESTED | T597 | Pending M5 bare-metal bring-up sweep. |
| `touchid-internal` | UNTESTED | T463 | Pending M5 bare-metal bring-up sweep. |
| `touchid-lid-disable` | UNTESTED | T463 | Pending M5 bare-metal bring-up sweep. |
| `usb` | UNTESTED | T605 | Pending M5 bare-metal bring-up sweep. |
| `usb-pd` | UNTESTED | T597 | Pending M5 bare-metal bring-up sweep. |
| `video` | UNTESTED | T603 | Pending M5 bare-metal bring-up sweep. |
| `video-enc` | UNTESTED | T603 | Pending M5 bare-metal bring-up sweep. |
| `webcam-pipeline` | UNTESTED | T602 | Pending M5 bare-metal bring-up sweep. |
| `wifi` | UNTESTED | T462 | Pending M5 bare-metal bring-up sweep. |
| `wifi7` | UNTESTED | T462 | Pending M5 bare-metal bring-up sweep. |
| `x86-compat` | UNTESTED | T604 | Pending M5 bare-metal bring-up sweep. |
