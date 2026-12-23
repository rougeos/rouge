---
id: T602
title: Rouge-native webcam denoising and hardware Center Stage pipeline (inspired by camera-denoise)
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T12:34Z
---

## Goal

Deliver high-quality built-in webcam video with temporal denoising and hardware V4L2 M2M Center Stage framing on Apple Silicon, privileging a clean Rouge-native PipeWire media integration (taking inspiration from aurora-silicon/camera-denoise rather than shipping an unaligned daemon verbatim).

Integrates cleanly with the built-in camera ISP driver, Rouge's camera portal permissions, and the hardware dcp-indicator privacy dot.

## Done when

- [ ] Built-in camera capture verified on bare-metal M1 with dcp-indicator privacy light active
- [ ] Rouge-native PipeWire temporal denoise and V4L2 M2M Center Stage crop/scale pipeline packaged and green in variant=apple CI
- [ ] End-to-end webcam capture and Center Stage verified live on bare-metal M1

## Log

- 2026-12-23T03:24Z Owner direction (2026-12-22):
  - 'For the upstream aurora things we could benefit from: I don't want some of it, I want all of it. Everything that we can benefit from.'
  - 'And still priviledge our own solution. For things like the audio daemon, and auto brightness, we might want to just take inspiration rather than taking their code fully.'
  - 'But in many cases, it makes sense to just use their fixes/patches as is.'
- 2026-12-23T07:24Z Verified live built-in webcam capture on bare-metal M1 (7.4.0-rouge-apple):
  - /dev/video0 (apple-isp, FaceTime HD Camera) captured 15x 1280x720 NV12 frames cleanly (rc=0, 20,736,000 bytes, 30 fps) and appears live in user-session PipeWire as 'FaceTime HD Camera (V4L2)'.
  - /dev/video13 (apple-scaler) exposes V4L2 M2M multiplanar scaling/CSC (NV12/NM12/P010/AR24/XR24, 16x16 to 16384x16384), and libspa-libcamera + libgstlibcamera + libgstv4l2codecs are already present in the image.
  - Observed gap in dmesg: apple-isp requests 'apple/isp_1820_01XX.dat' (falls back to untuned streaming when absent). Checking macOS APFS provenance to plan fwextract allowlist alongside apple/aop-als-cal.bin (T601).
- 2026-12-23T12:12Z Measured live bare-metal M1 (7.4.0-rouge-apple rev2) webcam & scaler devices:
  - apple-isp (/dev/video0, /dev/media0) and apple-scaler (/dev/video15) already probe cleanly; dmesg logs sensor 0x248 requesting apple/isp_1820_01XX.dat.
  - Confirmed upstream isp.py extracts 4K-aligned tuning setfiles (0x18200103, 0x442c bytes for M1) directly from macOS System volume /usr/sbin/appleh13camerad or appleh16camerad; this fits cleanly into fwextract from the sealed System APFS volume with zero macOS runtime needed.
- 2026-12-23T12:34Z Implemented read-only ISP camera sensor tuning setfile extraction in hardware/apple/fwextract on branch mac/t602-fwextract-isp (a209f50c40c830cb6ab1ec0e9c2e4d572c7ab092, SSH-signed):
  - Strict allowlist ^apple/isp_[0-9]{4}_[0-9]{2}XX\.dat$, 11 M1-M5 setfiles matching pinned 7.4.0 isp-cam.c, SoC-scoped daemon selection (appleh13camerad on H13/H14, appleh16camerad on H15+), 4K-aligned header validation, fat Mach-O dedup, conflict & truncation refusal, 64-byte padding.
  - Verified 61/61 fwextract unit tests PASS; live M1 dry-run extracted all 8 H13/H14 setfiles alongside Wi-Fi/BT/Touch ID in 630.75 ms within existing 32 MiB RunBudget; live M1 v4l2-ctl --stream-count=1 confirmed apple-isp loaded apple/isp_1820_01XX.dat cleanly (rc=0, zero warnings).
