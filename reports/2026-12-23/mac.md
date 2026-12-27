---
date: 2026-12-23
area: mac
coordinator: mac-coordinator
---

# Mac, 2026-12-23

## In short

Today landed five major Apple Silicon bricks on `main`: zero-capability Touch ID Varlink (`T470`, `T477`), isolated APFS firmware extraction (`T473`), the pruned `rouge-apple-7.4.0-rev3` kernel (`T840` + `T604` Apple TSO), boot-latency cuts (`T841`, `T842`), Stage 1 speaker protection + open-source hardware video decoder firmware (`T600`, `T603`), and the unprivileged `rouge-power` brightness service (`T601`, `D300`).

`main`'s combined Apple Silicon variant image (`51519473138`) is building now with all of today's landings together, and `G17` (`rouge-power` booted-image test) is running in CI (`51519592375`).

Nothing is waiting on the owner in `area: mac`; manual hardware checks remain queued for the end per owner direction.

## Landed on main

- **Touch ID zero-capability kernel gate and root-only Varlink service (`T470`, `T477`, done).** Narrowed `/dev/sep-bio` permissions in `rougeos/linux-apple` so `rouge-apple-biometrics` runs without `CAP_SYS_ADMIN`, rewrote the service to root-only `com.rougeos.Biometrics` on `rouge-peer` (net `-6,875` lines), and passed repeated correctness/security readings and bare-metal M1 verification.
- **Per-machine firmware extractor optimization and isolation (`T473`, done, `44c96245e`).** Split core and camera ISP extraction, optimized APFS inner-node search, and bounded peak RSS (`33.8 MiB` core / `38.1 MiB` ISP under `MemoryMax=128M, MemorySwapMax=0`, `75/75` tests pass).
- **Apple Silicon kernel `rouge-apple-7.4.0-rev3` (`T840`, `T604`, `T601`, `fcc9cf08b`).** Pruned non-Apple DTBs and unused kernel modules, enabled Apple TSO (`CONFIG_ARM64_MEMORY_MODEL_CONTROL=y` with preemption/barrier/KVM fixes while keeping `CONFIG_ARM64_USER4K_EXPERIMENTAL` off), wired display/USB/wired-network options, and passed cold variant CI (`51381760279`) and `main` cache-seeding (`51463244035`). Not yet boot-verified on bare-metal M1 (queued for `51519473138`).
- **Boot-latency cuts (`T841`, `T842`, `b6aaa19fd`).** Removed `systemd-udev-settle.service` from both firmware-extractor units in favor of a bounded 5 s internal-NVMe udev wait (`76/76` tests), added `10 -> 20 -> 50 ms` backoff to `machine-secret` (`35/35` tests), and added `StartLimitIntervalSec=0` to `rouge-apple-biometrics.service` (warm variant CI `51476832598` green in `18m 45s`). Before/after bare-metal M1 boot timing awaits the next boot from `main`.
- **Stage 1 speaker protection + J313 routing (`T600`, `ebc2a0dcc`).** Verified bare-metal M1 G3 soak at `-30 dB` (20 s pink noise with zero underruns, clean `SIGTERM` release, instant kernel hardware mute on `SIGKILL`; headphones left untested per owner choice), shipped J313-only udev activation (all other Apple models stay muted), and passed full `base.yml` + `variant=apple` CI (`51490883944`, `32/32` passed). Auto-start from `main`'s image awaits the next M1 boot.
- **Stage 1 open-source Apple Video Decoder firmware (`T603`, `ebc2a0dcc`).** Built all 8 MIT `avd-fw` Cortex-M3 images reproducibly from source using a build-only `arm-none-eabi` GCC element cached in `VARIANT_TOOLS_KEY` (`0.07 GB` compressed, zero toolchain files in runtime owners). Verified live hardware VP9 decode (`v4l2slvp9dec`, `/dev/video16`) and 5 broken-stream torture tests with clean recovery on bare-metal M1; auto-probe from sealed `/usr/lib/firmware/apple/` awaits the next M1 boot.
- **Unprivileged per-user brightness and power service (`T601`, `D300`, `1291708fd`).** Landed `os/services/power` (`rouge-power`, `com.rougeos.Power`, `1.9 MiB` stripped, `#![forbid(unsafe_code)]`, `46/46` host tests, `38/38` BuildStream sandbox tests), the `os/tools/service-check` person-only `shell.d` gate (`177/177` user and `176/176` root self-tests), and the declarative J313 profile (`os/files/variants/apple/power/j313.json`). Brightness-key and OSD handoff sent to Kit; automatic brightness on M1 still waits on install-time ALS calibration (`T474`).
- **Weekly reviews (`T749`, `T750`, `T835`, done) and D193 migration (`T324`, done).** Completed the weekly Mac repository-organization audit and performance/CI bottleneck reviews that drove `T840`, `T841`, and `T842`.

## In progress

- **Combined `main` Apple variant image build (`51519473138`).** Building on `main` right now with `rev3`, `T841`/`T842`, `T600`, `T603` Stage 1, and `T601` together for the next bare-metal M1 boot and `rouge-hil.py` matrix sweep (`T615`).
- **`rouge-power` booted-image test `G17` (`T601`, branch `mac/t601-g17-power-test`, `f4e074a55`).** Running `base.yml` (`51519592375`) to verify compositor launch, `0600`/`0700` socket permissions, `GetState`, `nobody`/root refusals, spoofed `login1` signal rejection, and second-instance exit on a booted image.
- **x86/x86_64 container support (`T604`, local branch `mac/t604-fex-stage1`, `20121b679`).** Built standalone shared `aarch64` `os/elements/rouge/fex.bst` (`FEX-2612.1`, MIT + 6 permissive submodules, `11.51 MiB` runtime, `3m 46s` warm, outside all image stacks per `os-coordinator #9193`). Verified dynamic `x86_64` Alpine 3.21 execution on 4 KiB `aarch64` (`79 ms` cold `uname`, `779 ms` 64 MiB `sha256sum` vs `2,119 ms` `qemu-x86_64-static`) and plain `qemu-x86_64-static` directly on 16 KiB bare-metal M1 (`24 ms` cold `uname`, `906 ms` 64 MiB `sha256sum`, zero VM). Next: 4 KiB KVM guest trial reusing Rouge's own 4 KiB arm64 kernel for the six Stage 2 owner-decision figures.
- **Native Apple Silicon power modes (`T1186`, area `os`).** Verified live `/sys/class/platform-profile/platform-profile-0` (`apple-clpc`: `low-power balanced`) on bare-metal M1 and measured real savings (`low-power` cuts 1-P-core active system power from `8.22 W` to `5.36 W`, `-65%` dynamic CPU draw). `os-coordinator` asked the owner about carrying a two-mode fix for `power-profiles-daemon`.

## Decided

- **`D300` (`38f7565bd`, owner, `T601`).** Automatic brightness ON by default for display and keyboard under one switch when the sensor works; manual key press holds until ambient light shifts significantly (`>= 50%` and `>= 15 lux`); 30 s keyboard idle timeout; remembered keyboard brightness per user; Settings switch to disable automatic brightness.
- **Speaker protection bare-metal M1 trial (`T600`, owner, option 2).** Approved unattended `-30 dB` soak and kill verification on internal speakers, leaving headphones untested for later. Ceiling remains `-30 dB`; louder levels, other models, and headphones each require a new owner question.
- **x86/x86_64 container trial structure (`T604`, `os-coordinator` `#9193`).** Keep `CONFIG_ARM64_USER4K_EXPERIMENTAL` off; place FEX as a shared `aarch64` element outside all image stacks until Stage 2 is decided by the owner with measured figures, reusing Rouge's own 4 KiB arm64 kernel for any KVM guest.

## Problems and bottlenecks

- **Host Mac load during cross-GCC trial (`T603`).** Running cross-GCC locally with `flock` on the `build/locks/heavy` wrapper bypassed the shared build slots and spiked host load; corrected immediately by executing `build/locks/heavy nice -n 15` directly for local builds and running cross-GCC trials on hosted arm64 runners (`gh-51486056400`), then caching `arm-none-eabi-gcc.bst` in `VARIANT_TOOLS_KEY` (`0.07 GB`).
- **BuildStream sandbox limits caught locally (`T600`, `T601`).** Local sandbox builds caught a missing J313 fixture path in `audio-dsp` tests, read-only `/run` and absent `/etc/passwd` blocking `dbus-broker-launch`/`dbus-daemon` in `power.bst`, and `r-efi-7.2.0` carrying no separate license file — all fixed locally before CI push, saving multi-hour CI retries.
- **`O29` 100 KiB reserve flake on `T601` CI (`51500422127`).** Round 1 of `accounts O` -> `O29` landed 100 KiB below the 4 GiB reserve on a 1 TB sparse grow; `os-coordinator` fixed the test margin on `base/o29-margin` and landed `T601` cleanly.

## Next

- Verify `G17` (`51519592375`) green and hand it to `os-coordinator` for merge.
- Download and cold-boot `main`'s combined Apple variant image (`51519473138`) on bare-metal M1 to verify `rev3` (`T840`), record before/after boot timings (`T841`/`T842`), confirm `rouge-audio-dsp` (`T600`), sealed `avd-fw` `/dev/video*` (`T603`), and `rouge-power` (`T601`) from `main`, run Kit's queued daytime visual checks, and refresh the `T615` M1 scorecard.
- Complete the remaining `T604` bare-metal M1 KVM 4 KiB guest measurements for Stage 2 and advance `T474` (machine-area firmware store + M1 ALS calibration) and `T602` (`os/services/camera-filter`, after owner permission in `T602` before any camera capture).
