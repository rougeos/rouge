---
date: 2026-12-22
area: mac
coordinator: mac-coordinator
---

# Mac, 2026-12-22

## In short

The Apple Silicon variant booted cold on bare-metal M1 (`cee5fa24`), closing per-machine firmware extraction (`T462`) and root-only Touch ID (`T463`) with zero failed units, automatic Wi-Fi/Bluetooth bring-up, and hardware Honeykrisp Vulkan 1.4.

The uncompromising M1/M5 hardware validation scorecard (`T615`) landed on `main` at **38 / 58 PASS (65.5%)** on M1, `rouge-apple-7.4.0-rev2` (`T597` + `T470` + `T595`/D405) was pushed and kicked off Batch 1 variant CI (`51273535864`), and the full signal-path speaker protection + DSP design (`T600`) was approved by `os-coordinator`.

Nothing is waiting on the owner right now; all active bricks are moving autonomously.

## Landed on main

- **Apple Silicon kernel rebased to Linux 7.4 (`T328`, `4e940980`).** Passed variant CI (`50990960880`) and bare-metal M1 verification with zero failed units, verified SEP derive and machine-secret clear, and desktop session on OpenGL ES + Honeykrisp Vulkan.
- **Per-machine vendor firmware extractor (`T462`, closed at `2327b9fc8`).** Verified cold-boot bare-metal M1 (`cee5fa24`): `fwextract` (`1.724 s`, `0.7 SAFE`) and `wireless-load` (`1.194 s`) automatically brought up `wld0` (`brcmfmac`), `hci0` (`hci_bcm4377`), and Touch ID calibration under `lockdown=[integrity]` and `module.sig_enforce=1`.
- **Touch ID D-Bus service, root-only first landing (`T463`, closed at `2327b9fc8`).** Verified cold-boot D-Bus activation on bare-metal M1 as UID `851` (`1.1 OK`), with non-root callers refused at the bus until pre-consumer hardening (`T477`) lands.
- **Uncompromising M1/M5 hardware validation matrix (`T615`, `f9608ffc1`..`bb9553fb6`).** Tracks 69 features (60 automated probes + 9 manual; 58 applicable on M1, 69 on M5) with 27 unit tests. Live bare-metal M1 sweep recorded **38 / 58 PASS (65.5%)**, 9 PARTIAL, 4 FAIL (`ane`, `hibernation`, `video`, `x86-compat`), 7 UNTESTED — including `bench-cpu` (36.1 Mops/s, 8 cores full boost), `bench-gpu` (58.0 GiB/s Honeykrisp Vulkan 1.4.354), `idle-power` (3.93 W display-on idle, 15 DARTs suspended), `haptics-palm`, and `awdl`.
- **Kernel security audit & ANE audit (`T597`, `e4df85cbf`).** Full commit-by-commit audit of the Aurora Beta kernel plus focused ANE driver audit (`hardware/apple/docs/kernel-audit/7.4.0-aurora-beta.md`).
- **Auto-brightness core crate (`T601`, `5f1c2329b`, `afacedfb4`).** Zero-crate, zero-`unsafe`, pure-integer Rust crate + `j313` profile (`13/13` tests); verified live zero-privilege `logind.Session.SetBrightness` for both panel and keyboard backlight from `user@1000.service`.
- **User pain points & ideas synthesis (`e6ef3b821`).** Extracted Apple Silicon Linux feature priorities into `hardware/apple/docs/user-pain-points-and-ideas.md`.
- **Speaker protection option (b) design (`T600`, `dc8244091`).** Replaced the timer-only prototype with a full signal-path DSP + limiter design approved by `os-coordinator` (`#4123`); refined on the work branch per `D186`.
- **Speaker ceiling decision (`T434`, closed).** Per the owner's answer, skipped the temporary kernel speaker ceiling and kept internal speakers muted until `rouge-audio-dsp` lands.

## In progress

- **Batch 1 (`7.4.0-rev2` kernel + `T470` zero-cap biometrics + `T595`/D405 `macaudio` UID 853 gate + 6 audit Kconfig disables).** `rouge-apple-7.4-rev2` (`066e2f26b595`) and signed tag `rouge-apple-7.4.0-rev2` pushed to `rougeos/linux-apple.git`; cleared Batch 1 commit (`0300da2aa`) pushed to `base/variant-apple` and building in variant CI (`51273535864`).
- **Touch ID pre-consumer hardening & D227 rename (`T477`, branch `mac/t477-biometrics-hardening`).** All 18 files complete (`com.rougeos.Biometrics` rename + every outside-review finding + control drain cap); paused for test runs until host Mac load clears after the owner's design rounds.
- **Signal-path speaker protection & DSP engine (`T600`, branch `mac/t600-audio-dsp-v2`).** 7-point safety design approved (`#4123`, zero guessed numbers in Stage 1 at `-23 dB`, hot-start thermal model, worst-case burst protection, `snd-aloop` fixed-format boundary, full 37-control audit). Subagent writing the plain zero-device limiter library and adversarial tests (holding local compiles until host load clears).
- **Live M1 display & camera telemetry (`T598`, `T602`, `T599`).** Verified live 15-frame `1280x720@30fps` NV12 webcam capture on `/dev/video0` (`apple-isp`, live in PipeWire) and V4L2 M2M `apple-scaler`; sent live Display P3 EDID and `panel_geometry` telemetry to `kit-coordinator` for `T606`/`T529`/`T531`; recorded stock Mesa `26.2.8` GL/Vulkan renderers on M1 (Flatpak sandbox sample pending).
- **Cross-team M1 defect reports.** Captured and reproduced two desktop bugs on live M1 for `kit-coordinator`: frameless window top-edge contrast in light mode (`T622`) and `SIGSEGV` in Kit apps on compositor exit (`T623`, 5/5 repro).

## Decided

- **Skip kernel speaker ceiling, go straight to `rouge-audio-dsp` (`T434`, owner, 2026-12-22).**
- **Narrow kernel UID gate for speaker protection (`T595` / `D405`, owner, 2026-12-23 UTC).** `speaker_protection_uid=853` in `rougeos/linux-apple` keeps `rouge-audio-dsp` at zero capabilities.
- **No system daemon for auto-brightness (`T601`, `os-coordinator` ruling `#3909`).** Runs unprivileged in the user session via `logind.Session.SetBrightness` + `iio-sensor-proxy` + compositor idle.
- **Hold ANE out of `7.4.0-rev2` (`T605`, `os-coordinator` ruling `#3979`).** `/dev/accel/accel*` waits for its own gated task naming a Rouge consumer, device access rule, and outside readings.
- **Skip timer-only v2 speaker lease; build full signal-path DSP + limiter (`T600`, `os-coordinator` `#4048` / `#4123`).** Caught that v2 holds TAS5770 at `0 dB` expecting an active limiter in the signal path; confirmed the earlier prototype never touched hardware.

## Problems and bottlenecks

- **Critical hardware-safety catch on `T600` Stage C1b (`#4048`).** Timer-only renewal under `macaudio` v2 would have left TAS5770 amps at `0 dB` with no limiter; caught in review before touching hardware and pivoted cleanly to option (b).
- **Host Mac load & disk pressure (`T626`, `#4043`).** Reclaimed ~112 GiB total across obsolete M1 images, OrbStack temp trees, and 10 duplicate 1.8 GiB git promisor packs (which also slowed the `linux-apple` push from >6 min to 19.8 s once deduplicated). Stopped a runaway `build/` search from a subagent and held local compiles/BuildStream checks while the owner's design rounds run.
- **Missing local BuildStream builds earlier in the day (`T462`/`T463`).** Cost two ~35 min variant CI failures; fixed by enforcing local BuildStream verification before every push.

## Next

- Verify Batch 1 CI (`51273535864`) green and cold-boot `7.4.0-rev2` on bare-metal M1 for `T470` (zero-cap Touch ID enroll/delete + non-service refusal) and `T595` (`speaker_protection_uid=853` refusal) proofs.
- Once host Mac load clears: run `T477` full test suites (through `build/locks/heavy`) and submit for repeated outside readings, then run the `T600` plain limiter library test suite and build the loopback + hardware PCM audio loop for outside readings and owner-approved staged soak.
- Propose `apple/aop-als-cal.bin` (`T601` / `sensors-aop`) and `apple/isp_1820_01XX.dat` (`T602` / `webcam-pipeline`) `fwextract` allowlist additions once `T600` progresses, and continue burning down remaining M1 scorecard gaps (`power-profiles`, `display-p3`, `s2idle`/`deep-sleep`, `flatpak-gpu`).
