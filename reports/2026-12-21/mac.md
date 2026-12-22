---
date: 2026-12-21
area: mac
coordinator: mac-coordinator
---

# Mac, 2026-12-21

## In short

Apple Silicon support moved into the main repository today: the Mac kernel fork and hardware variant (`c44922df`), the Apple Secure Enclave machine-secret keeper (`575b47a1`), and the host-side HIL regression runner (`15e4dcd0`) are all landed on `main`, and an M1 MacBook Air is running the Rouge desktop with hardware Vulkan/OpenGL ES acceleration, dark-mode apps, and desktop rounded corners.

The Linux 7.4.0 kernel rebase (`T328`) is already pushed to `rougeos/linux-apple` (`rouge-apple-7.4.0-rev1`) and building in CI.

The one item waiting on you is `T434`: deciding whether first usable M1 speakers should use an opt-in continuous-safe ceiling in our kernel fork or a userspace lease daemon.

## Landed on main

- **Apple Silicon hardware variant and kernel fork (T324 Stage A, T305, D195; `c44922df`)**: created public fork `rougeos/linux-apple` (`rouge-apple-7.3.9-rev6i`, 41 signed commits) and landed `os/elements/variants/apple/` with 16 KiB pages, signed modules, and sealed UKI. Verified on full merge run `50854677304` (25/25 jobs, 66.5 min) with zero generic cache-key drift on `x86_64` and `aarch64`.
- **Apple Secure Enclave machine-secret keeper (T324 Stage B, T305; `575b47a1`)**: landed `hardware/apple/sep/` (`/usr/libexec/rouge/variants/apple/machine-secret`, MIT, zero external crates). Verified by two outside readings, independent recomputation of all 64 RFC 9380 and golden vectors, live M1 hardware unlock of `/dev/mapper/rouge-machine-area`, and green CI run `50945073962` (variant job 21.6 min, full run 43.8 min).
- **Host-side HIL regression runner (T324 Stage C2; `15e4dcd0`)**: landed `hardware/apple/hil/` (MIT, Python standard library only) with 13/13 offline tests passing and all hardware baselines kept outside the public repository (D193). Not yet run end-to-end against Linux 7.4.0.
- **Bare-metal M1 MacBook Air verification (T364)**: non-destructive USB NBD boots on Rev 6h/6i confirmed 16 KiB `lockdown=integrity` with `tainted=0`, zero failed systemd units, automatic SEP unlock, native V8 JIT + Honeykrisp Vulkan + OpenGL ES dmabuf at 60 Hz, 1.5x/1.75x display scaling, FaceTime HD camera, 3-mic array, and visual verification of desktop rounded corners (`T431`) on the M1 GPU. Not yet verified: deep sleep/wake with the compositor, external 5K display hotplug, and Wi-Fi/Bluetooth/ALS (pending per-machine vendor firmware extraction).

## In progress

- **T328 (`mac-coordinator`)**: rebased `rougeos/linux-apple` onto upstream `aurora-silicon/linux` `dist-7.4.0-aurora3` (41 signed commits, `rouge-apple-7.4.0-rev1` at `a1d5115b`), moved Rouge SEP UAPI constants out of upstream's range (`0x4000_0000`/`0x8000_0000`, `0x70`/`0x71`) with matching keeper update `cbaddcb1`, merged `origin/main` (`4afb77d8`, carrying desktop pin `8af969d2` and containers) into `base/variant-apple` (`40c17018`), and started our first `variant=apple` + `variant-only=true` CI run (`50990960880`). Waiting on CI completion and bare-metal M1 boot + SEP `derive`/`clear` check before merge.
- **T364 (`mac-coordinator`)**: local Linux 7.4.0 kernel and `cbaddcb1` keeper binaries are staged for bare-metal M1 boot verification once `main`'s `4afb77d8` dev image publishes.
- **T316 (`base/audio-dsp`)**: parked untouched after two outside-review rounds flagged model and sensing invariants on the generic OS service; deferred to the later full-headroom active IV-sense stage.

## Decided

- **D193 (owner, T302)**: Apple Silicon hardware work lives in `hardware/apple/` with area `mac` and decision range `D300–D399`; all Apple hardware interface notes and raw observations stay strictly in a private repository.
- **D195 (owner, T326)**: the Mac variant's kernel lives in our own public fork (`rougeos/linux-apple`) with our patches as commits on top, keeping `rougeos/rouge` pure MIT (`D122`).
- **Coordinator choice (with `os-coordinator`)**: parked the generic `audio-dsp` service (`T316`) rather than carrying a generic OS service, fixed UID, and privileged boot oneshot just to hold a static speaker ceiling, and escalated the opt-in kernel ceiling option to the owner (`T434`).

## Waiting on the owner

- **T434** (asked 2026-12-22T04:54Z): whether to enable a fixed, opt-in continuous-safe speaker volume ceiling per verified model in `rougeos/linux-apple` (starting only with M1 13-inch MacBook Air after a bare-metal thermal soak) or keep speakers muted in the kernel and build a slim userspace lease service (`T316`) now.

## Problems and bottlenecks

- **Cold Apple kernel CI time**: a cold Apple kernel build takes ~89–90 minutes on `ubuntu-24.04-arm` (measured in run `50929317508` after cache eviction; warm builds drop to 21.6 minutes as measured in run `50945073962`). Using `variant-only=true` runs (`T320`) and keeping the variant kernel cache entry from being evicted removes ~68 minutes per iteration.
- **Generic audio-dsp service overhead (`T316`)**: two outside-review rounds blocked carrying a generic OS protection daemon for a static ceiling; pivoting to `T434` removes that blocker for first usable speakers.
- **Session resume deadlock (`T443`)**: `rouge-compositor` currently deadlocks on any VT switch or sleep/wake across all GPUs, holding bare-metal M1 sleep/wake verification until an image carries the landed fix (`aa58988a`).
- **Per-machine vendor firmware**: Wi-Fi (BCM4378), Bluetooth, and ALS on M1 still need per-machine vendor firmware extraction from macOS Preboot before those subsystems can be tested on Linux.

## Next

- Complete `T328`: read `variant-only=true` CI run `50990960880`, boot Linux 7.4.0 + `cbaddcb1` SEP keeper + `4afb77d8` desktop on bare-metal M1, verify `derive`/`clear` and `rouge-hil.py`, and land `base/variant-apple` on `main`.
- Execute your decision on `T434` (if approved: run the M1 J313 continuous full-scale thermal soak, record `D300`, and land the opt-in kernel ceiling plus WirePlumber drop-in).
- Verify VT switch and deep sleep/wake on M1 once the desktop image carries `T443`'s fix (`aa58988a`), then begin M5 MacBook Air (`T8142`) bring-up on Linux 7.4.0.
