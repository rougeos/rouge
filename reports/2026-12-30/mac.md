---
date: 2026-12-30
area: mac
coordinator: mac-coordinator
---

# Mac, 2026-12-30

## In short

Today we lifted the M1 (`j313`) hardware scorecard to **`52/58` (`89.7%`, Security & SEP `6/6 = 100%`)** on `main` (`612527c836`), closing four Mac tasks (`T1874`, `T2766`, `T2767`, `T2805`) alongside live verification of automatic brightness (`T601`), offline Recovery extraction (`T474` Phase 3a), and Phase 2 acoustic speaker DSP tuning (`T600`). We published signed dev image `1.20261230.10080` carrying Image 31, kernel `rev10`, dynamic WirePlumber speaker attachment, and Touch ID lid-close refusal, and verified live OTA `rouge-update`, rollback, and re-apply end-to-end on internal NVMe.

On the Apple Neural Engine (`T2621`, our owned piece of the final five matrix items), our clean-room pure-Rust ONNX compiler executed 100% of the 24-layer Cohere Transcribe 2.0 Nano encoder live on M1 silicon across 5s, 15s, and 35.2s audio windows with exact 0% WER speech transcription and zero kernel faults, and the confined `os/services/dictation/` daemon plus `72-accel-rouge-apple.rules` passed two full rounds of both outside security readings (`0` Critical/High findings) and is now with `os-coordinator` for review.

What needs the owner's attention next is plugging the external 5K display on `rev10` when convenient (`ext-display` → `53/58`, `91.4%`) and, once ready, running a short macOS CoreML pass on the same M1 laptop for head-to-head comparison numbers to hand to `branding-coordinator`.

## Landed on main

- **Built-in Speakers dynamic WirePlumber attachment (`T2766`, `e2e50e0266`, closed `bf5bf6960f`).** Diagnosed a live first-sign-in `uaccess` race where static PipeWire configuration failed before VT switch; replaced it with an isolated optional WirePlumber script (`os/files/variants/apple/wireplumber-scripts/speakers-loopback.lua`) that attaches and detaches `RougeSpkLoop` cleanly on seat switches and `/dev/snd` readiness. Passed Apple CI (`52717449295`), merged, cleaned up branch/worktree/caches, and verified live on the M1 laptop across fresh sign-in and VT switch.
- **Touch ID refused while lid is closed (`T2767`, `92f03df663`, scorecard `612527c836`).** Live lid-close testing showed Touch ID needed a software lid guard. Implemented a fail-closed `org.freedesktop.login1.Manager.LidClosed` watcher in `hardware/apple/biometrics` (returning `com.rougeos.Biometrics.Unavailable` approved by `kit-coordinator`, zero added unit privileges), passed two full rounds of both outside security readings (`codex` Astra 6.3 xhigh and `agy` Gemini Neon 4 high, scratch folders emptied), `os-coordinator` read, `56/56` tests, offline BuildStream `variants/apple/biometrics.bst`, and Apple CI (`52724401420`). Verified live on `1.20261230.10080` across mid-scan lid close, closed refusal, reopen recovery, and `systemd-logind` restart, bringing Security & SEP to `6/6` (`100%`) and the M1 scorecard to `52/58` (`89.7%`).
- **NVMe dual-boot and live OTA update/rollback verified (`T1874`, closed `bf5bf6960f`).** Published signed `ghcr.io/rougeos/rouge-apple-dev:1.20261230.10080` (`52733453107` green: Image 31 + kernel `rev10` + `T2766` + `T2767`), verified plain `rouge-update`, `rouge-update back`, and `rouge-update --again` cleanly with zero failed units, reported completion to `os-coordinator` (`T1877` item 3), and cleaned up merged `mac/kernel-rev10-ane` branch/worktree/caches.
- **Ambient light sensor extraction boot-order fix (`T2805`, `8843c4b0bc`, closed `38e9a897fd`).** Caught a boot-time lock collision on `1.20261230.10080` between `rouge-apple-fwextract-als.service` and `rouge-apple-fwextract-isp.service`; added order-only `After=rouge-apple-fwextract-isp.service` plus regression test (`96/96` `fwextract` tests), passed Apple CI (`52822939823`), merged, and cleaned up branch/worktree/caches. Live boot verification awaits the next M1 image carrying Image 34.
- **Scorecard milestones verified right before midnight (`T601`, `T474`, `T600`, `953de447ba`, `3bd210e9fe`).** Verified `auto-brightness`, offline Recovery extraction with macOS hidden (`rouge-only-install`), and Phase 2 acoustic speaker DSP tuning at `-30.00 dB` ceiling live with the owner on the M1 laptop (`48 -> 51/58` ahead of today's `T2767` landing to `52/58`).

## In progress

- **Apple Neural Engine (`ane`) clean-room compiler and confined dictation service (`T2621`, `mac-coordinator`).**
  - Verified kernel `rev10` on the M1 laptop: `ane.ko` stays blacklisted on default boot with `apple-isp` (`/dev/video0`) independent, and manual `modprobe ane` initializes `/dev/accel/accel0` with DART containment armed and zero extra taint.
  - Verified all Level 0 (`14/14`), Level 1 (`4/4`), and Level 2 primitive (`26/26`) cases plus the full 24-layer Cohere Transcribe 2.0 Nano encoder (`100%` ANE coverage, `0` host fallback) across 5s (`54` subgraphs), 15s (`56` subgraphs), and 35.2s (`98` subgraphs) audio windows live on M1 silicon — achieving exact `0%` WER end-to-end speech transcription through our pure-Rust mel frontend and 4-layer decoder with zero IOMMU/DART faults or timeouts.
  - Implemented the confined `os/services/dictation/` daemon (`rouge-dictation` UID/GID `863`, `rouge-accel` GID `846`, `72-accel-rouge-apple.rules` stripping `uaccess`, `DevicePolicy=closed`, `rouge-peer` Flatpak/unit refusal, `openat2(RESOLVE_NO_SYMLINKS|RESOLVE_BENEATH)`, pure-Rust RFC 8032 Ed25519 + zero-TOCTOU SHA-256 verification, 1-shot worker subprocess, standard Linux DRM accel UAPI only) on local branch `mac/t2621-dictation-service` (`ed22bea27b`; `ane.ko` remains blacklisted). Passed Round 1 (`45` findings fixed red-before-fix) and Round 2 (`0` Critical/High findings; `7` polish items fixed red-before-fix) of both outside security readings, `38/38` release tests on both macOS and Linux `aarch64`, ELF64 PIE/Full RELRO/NX/symtab audits, and all 6 repo checks; handed to `os-coordinator` for review.
  - Built zero-dep macOS CoreML Nano benchmark tooling under untracked `build/t2621/bench/` ready for a same-M1 comparison pass to hand to `branding-coordinator`.
- **Battery life and idle wakeup telemetry (`T2274`, `mac-coordinator`).** Ran live bare-metal `power-bench.py` (`standard` 60 s profile) on `1.20261230.10080`, confirmed `0.0` GPU IRQ/s at idle and WKDM zram throughput advantages over `zstd`, and sent the idle daemon wakeup audit to `os-coordinator`.
- **Next M1 dev image publish (`mac-coordinator`).** Holding the next `rouge-apple-dev` publish for Image 34 (`52866406580`, Desktop 82 + `T2805` ALS boot-order fix), per `os-coordinator`'s guidance; also queued Kit (`T2772`, `T2751`, `T2755`, `T1151`, `T2837` watts on Desktop 84) and Apps (`T2760`, `T2769`) verification items for the next normal M1 laptop visit.

## Problems and bottlenecks

- **Live M1 ANE bring-up uncovered four subtle compiler/hardware invariants** (fixed and locked down in static validation under untracked `build/t2621/compiler/`): hardware tile-height cap (`<= 128`), legal lane-mode pairing for 8-head attention (`KBase` / active lanes), 2 MiB L2 input ring wrap on 35s windows, and wide-channel `RMSNorm` strip-tiling. Adding a post-recovery canary guard to our bisect tool also prevented consecutive-timeout driver wedges during bring-up.
- **Outside security reviews caught real defects early (`T2767` and `T2621`).** Two-harness reviews (`codex` Astra 6.3 xhigh + `agy` Gemini Neon 4 high) found `16` issues on `T2767` and `45` Round 1 + `7` Round 2 issues on `os/services/dictation/` (including release-mode `debug_assert_eq!` UB, `SCM_RIGHTS` FD accumulation, `close_range` return-value handling, and `openat_beneath` `O_NONBLOCK`), all fixed red-before-fix before CI.

## Next

- Complete `os-coordinator` review of `mac/t2621-dictation-service` (`ed22bea27b`), run CI plus unprivileged/Flatpak `/dev/accel/*` refusal tests, and un-blacklist `ane.ko` to move `ane` to PASS (`54/58`, `93.1%`).
- Verify `ext-display` (external 5K display on `rev10`) with the owner when convenient (`53/58`, `91.4%`), and run a live mic transcription test plus same-M1 macOS CoreML Nano benchmark pass for `branding-coordinator`.
- Publish the signed M1 dev image once Image 34 lands on `main`, verify `T2805` clean boot ordering, and batch Kit/Apps Desktop 82+ checks (`T2760`, `T2769`, `T2772`, `T2751`, `T2755`, `T1151`) and `T2846` plugged-in `upower`/udev timing capture.
