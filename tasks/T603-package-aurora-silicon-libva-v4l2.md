---
id: T603
title: Package aurora-silicon/libva-v4l2_request for Apple Silicon hardware video decode/encode
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T23:46Z
---

## Goal

Package upstream aurora-silicon/libva-v4l2_request (GPL-3.0) as a pinned from-source BuildStream element under os/elements/variants/apple/ so rougeos/rouge remains 100% MIT (D122, D195).

Enables VA-API hardware video decode and encode on the Apple Video Decoder (H.264, HEVC, VP9, AV1, ProRes) including zero-copy AV1 film grain synthesis.

## Done when

- [ ] os/elements/variants/apple/libva-v4l2-request.bst pinned by commit, built locally in BuildStream, and green in variant=apple CI with zero generic cache keys moved
- [ ] Bare-metal M1 verifies VA-API hardware decode (H.264/HEVC/AV1) via vainfo and real video playback with AVD firmware loaded

## Log

- 2026-12-23T03:24Z Owner direction (2026-12-22):
  - 'For the upstream aurora things we could benefit from: I don't want some of it, I want all of it. Everything that we can benefit from.'
  - 'And still priviledge our own solution. For things like the audio daemon, and auto brightness, we might want to just take inspiration rather than taking their code fully.'
  - 'But in many cases, it makes sense to just use their fixes/patches as is.'
- 2026-12-23T03:24Z os-coordinator #3503 confirmed libva-v4l2_request is added files only (ordinary variant element with allowed-paths, no replacement seam); first verify libva presence and VA-API driver search path in the image.
- 2026-12-23T03:30Z Measured libva and upstream aurora-silicon/libva-v4l2_request readiness:
  - libva 2.24.1 is already present in both generic and apple images (via platform.bst / vm/mesa-default.bst) with default search path %{libdir}/dri:%{libdir}/dri/intel-vaapi-driver:%{libdir}/dri/nvidia-vaapi-driver:%{libdir}/GL/lib/dri.
  - Upstream default branch avd-fixes HEAD d602763601aa5f9864246007c7bc7c210f952263 (GPL-3.0, Meson, version 1.3.r11) builds cleanly against existing fdsdk 26.08.6 deps (buildsystem-meson, libva 2.24.1, libdrm 2.4.134, linux-headers v6.18.41).
  - Packaging note: must pass -Ddriverdir="%{libdir}/dri" (since libva.pc exports the colon-separated search path) and -Dstrip=false for BuildStream's standard strip/debug split.
- 2026-12-23T03:31Z OS coordinator: an additive element of the variant, with four conditions given to the Mac coordinator: no file of the GPL source in this repository; a source pinned at a release tag, or the question of a mirror of ours put to the owner if only a branch holds it; the program in the image that would load the driver is named first (sandboxed players take such drivers from their runtime, and their device access is refused by the ceiling, the owner's ruling to change); the driver's file named exactly in allowed-paths
- 2026-12-23T03:31Z os-coordinator #3519 conditions before writing any element:
  - A VA-API driver runs inside the decoding process: Flatpak players/browsers load VA-API drivers from their Flatpak runtime extension (not the host image) and require a D184 device-node ruling for V4L2/AVD access. Adding it only to the host image would ship files nothing loads today.
  - Must pin an immutable release tag (not a rebasable branch, or propose an org mirror with tag to the owner), zero GPL files/patches in rougeos/rouge, and exact driver path in allowed-paths.
  - Next: design the Flatpak VA-API extension + D184 device-node boundary with os-coordinator before packaging.
- 2026-12-23T05:38Z Logged bare-metal M1 cold-boot observation from cee5fa24 (per os-coordinator #3706):
  - apple_avd probed before rouge-apple-fwextract ran and requested apple/avd-fw-v2-t0.bin (error -2); keeping fwextract's allowlist untouched while T603 stays held pending a named consumer program and D184 device-node ruling.
- 2026-12-23T11:07Z Verified open-source AVD firmware provenance (needed alongside libva-v4l2_request for apple/avd-fw-v2-t0.bin on M1 and avd-fw-v3..v5 on M2-M5):
  - Upstream aurora-silicon/avd-fw (MIT license, ~119 KiB source, HEAD 47902511aa2f) builds all 8 bit-for-bit reproducible ARM Cortex-M3 firmware images (avd-fw-v2-t0.bin through avd-fw-v5-t2.bin) cleanly from C source using clang + lld + llvm-objcopy + meson (all already present in freedesktop-sdk 26.08.6), with a native host queue-test suite.
  - Installs directly into sealed /usr/lib/firmware/apple/avd-fw-*.bin (no NVMe extraction, matching fwextract.py's sealed_image policy).
  - Note: upstream currently has no release tags (branch main only); per os-coordinator #3519, packaging either pins an immutable tag (or org mirror tag with owner sign-off) once the Flatpak VA-API extension and D184 device-node ruling are lined up.
- 2026-12-23T12:12Z Verified live M1 media devices and exact upstream pins for hardware video decode & encode:
  - Live M1 already probes apple-ave (/dev/video10, H.264/HEVC encode) and apple-jpeg (/dev/video11..14); avd (269080000.avd) only failed probe with ENOENT for apple/avd-fw-v2-t0.bin.
  - Pinned upstream commits verified:
  - aurora-silicon/avd-fw @ 47902511aa2f1e97ae0f9daaaf8f7a83ca30a094 (MIT; clang+lld+llvm-objcopy+meson builds all 8 reproducible M1-M5 Cortex-M3 images + native queue-test).
  - aurora-silicon/libva-v4l2_request @ d602763601aa5f9864246007c7bc7c210f952263 (GPL-3.0 upstream git_repo; meson against fdsdk libva 2.24.1 + libdrm + linux headers; supports both AVD stateless decode and AVE stateful encode + offline test suites).
  - Variant packaging requires two narrow path additions in os/tools/variant-check BOUND (usr/lib/firmware/apple/avd-fw-*.bin and %{libdir}/dri/v4l2_request_drv_video.so, plus Flatpak VA-API / D184 video-node policy); ready to align with os-coordinator once T600 & T477 clear.
- 2026-12-23T23:46Z OS coordinator: split in two.
  - First the decoder's firmware from source. The base's compiler has no target for its chip (freedesktop-sdk's LLVM on aarch64: AArch64, AMDGPU, BPF), so a small cross compiler is measured first, as a build tool only.
  - The VA-API driver waits: nothing in the image would load it, and sandboxed players would need a device permission that Flatpak does not have. That is a design and the owner's ruling (D184).
- 2026-12-23T23:46Z For the second half's design, read by the Flatpak coordinator in Flatpak's and freedesktop-sdk's sources, not tried:
  - Flatpak knows six device words (dri, all, kvm, shm, input, usb); none covers a video decoder. Such a decoder needs its video node and its media node.
  - The platform has places for Intel's and Nvidia's VA drivers only, and no general one.
  - A possible way: udev marks the decoder's nodes and never the camera's, and our Flatpak gives those to an app that may already use the graphics card. It is a patch of ours to Flatpak and the owner's ruling (D184).
  - Still to find out: which players decode through these nodes directly, with no VA driver at all.
