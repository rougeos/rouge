---
id: T602
title: Rouge-native webcam denoising and hardware Center Stage pipeline (inspired by camera-denoise)
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-26T14:24Z
---

## Goal

Deliver high-quality built-in webcam video with temporal denoising and hardware V4L2 M2M Center Stage framing on Apple Silicon, privileging a clean Rouge-native PipeWire media integration (taking inspiration from aurora-silicon/camera-denoise rather than shipping an unaligned daemon verbatim).

Integrates cleanly with the built-in camera ISP driver, Rouge's camera portal permissions, and the hardware dcp-indicator privacy dot.

## Choice

T602 (webcam temporal denoising pipeline) has an evidence gate before we build os/services/camera-filter: measure raw apple-isp temporal noise (with vs without tuning file, and with a prototype CPU temporal filter) plus macsmc_hwmon watt cost during ~10 s of 720p30 streaming. No photo or frame is saved to disk or moved off the laptop — only numeric noise/watt figures are printed — though the camera privacy LED will turn on briefly during the test. May we run this figures-only measurement on the M1 now, or hold it until you are next to the laptop?

1. Yes, run the figures-only noise and watt measurement now (no frames saved)
2. Hold until I am next to the laptop
3. Skip temporal denoising for now (rely on apple-isp tuning files alone)

## Answer

- 2026-12-26T11:21Z option 1: Yes, run the figures-only noise and watt measurement now (no frames saved); Feel free to save frames. Nothing critical visible right now. Just don't publish to the repo. But feel free to use [the laptop's] webcam as much as you need.

## Done when

- [x] Built-in camera capture verified on bare-metal M1 with dcp-indicator privacy light active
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
- 2026-12-23T12:12Z Measured live bare-metal M1 (7.4.0-rouge-apple rev2) webcam and scaler devices:
  - apple-isp (/dev/video0, /dev/media0) and apple-scaler (/dev/video15) probe cleanly; the tuning file requested by apple-isp can be extracted read-only from the sealed system volume.
- 2026-12-23T12:34Z Implemented read-only ISP camera tuning extraction in hardware/apple/fwextract on branch mac/t602-fwextract-isp (a209f50c40c830cb6ab1ec0e9c2e4d572c7ab092, SSH-signed; 11 tuning files matching the pinned 7.4.0 kernel):
  - Verified 61/61 fwextract unit tests PASS; live M1 test confirmed the tuning file loads with no warning (v4l2-ctl --stream-count=1, rc=0).
- 2026-12-23T13:41Z Completed security and architecture review of upstream aurora-silicon/camera-denoise (MIT, f783f6916b75):
  - Pure unprivileged user-session PipeWire filter using ARM64 NEON on M1-M3/720p and hardware AVE MCTF on M4-M5/1080p.
  - Shipping upstream verbatim would include unneeded plugin/blob paths and non-Rouge WirePlumber access handling; Rouge will instead design a minimal hardware-agnostic OS filter with an optional Apple hardware backend and fail-closed portal handling (design page next, after T600 and T477).
- 2026-12-23T13:42Z Coordinator (os): a page of design first. A filter that helps every laptop is an OS service, and only the part that is Apple's goes under hardware/apple. It sees every camera picture, so both outside harnesses read it. The variant's check gets the exact name of a unit when the unit exists.
  - The firmware reader's longer list waits for the OS coordinator's ruling and both outside readings, together with the light sensor's file (T601).
- 2026-12-23T14:49Z OS coordinator: the design page is accepted in a smaller form.
  - Phase 1 is the filter on the processor, only for machines we can test.
  - A measurement of the gain and the cost comes before the service. If the gain is small, it stops there.
  - No camera picture is taken or kept without the owner's word.
- 2026-12-23T14:51Z OS coordinator: ruled on the firmware reader's longer list. The camera's tuning files and the light sensor's calibration may be added; the video decoder's firmware stays out.
  - First a fault to repair: a failure in the camera's part would throw away the Wi-Fi and Bluetooth files too, and still report success. Each part is to be staged by itself.
  - Touch ID's part can already do this on main, and is repaired in the same change.
  - Then both outside readings, once for the whole.
- 2026-12-23T15:15Z OS coordinator: both outside readings of the firmware reader are done and the findings weighed.
  - One change of form: the camera's files are read by a run of their own, after Wi-Fi's. In one process, the camera's part could use up the memory or the time and cost the laptop its Wi-Fi.
  - Ten smaller changes went to the Mac coordinator, with the tests that prove them.
- 2026-12-23T16:26Z OS coordinator: the reader's part for the camera's tuning files is on main as 44c96245e, read whole before the merge. The camera itself is not tried yet.
- 2026-12-23T16:27Z Camera tuning extraction part merged on main at 44c96245e (rouge-apple-fwextract-isp.service, warm CI run 51376326551 GREEN in 21m 16s; live M1 verified 8 tuning files staged in 499 ms / 38.1 MiB peak with all 29 core files untouched).
  - Next on real M1 boot: verify both rouge-apple-fwextract and rouge-apple-fwextract-isp unit journals succeed and Wi-Fi comes up cleanly.
  - Camera filter pipeline itself stays queued behind T600 and T601; no camera capture without the owner's word.
- 2026-12-24T06:51Z asked: T602 (webcam temporal denoising pipeline) has an evidence gate before we build os/services/camera-filter: measure raw apple-isp temporal noise (with vs without tuning file, and with a prototype CPU temporal filter) plus macsmc_hwmon watt cost during ~10 s of 720p30 streaming. No photo or frame is saved to disk or moved off the laptop — only numeric noise/watt figures are printed — though the camera privacy LED will turn on briefly during the test. May we run this figures-only measurement on the M1 now, or hold it until you are next to the laptop? (1: Yes, run the figures-only noise and watt measurement now (no frames saved); 2: Hold until I am next to the laptop; 3: Skip temporal denoising for now (rely on apple-isp tuning files alone))
- 2026-12-26T11:21Z answered: option 1 (Yes, run the figures-only noise and watt measurement now (no frames saved)); Feel free to save frames. Nothing critical visible right now. Just don't publish to the repo. But feel free to use [the laptop's] webcam as much as you need.
- 2026-12-26T11:26Z Owner authorized Gate 1 webcam measurement (option 1) and untracked local frame capture; prepared bare-metal M1 temporal noise, CPU filter, and power-cost measurement harness under untracked build/t602/ queued for the next M1 boot.
- 2026-12-26T12:19Z Completed Gate 1 bare-metal M1 webcam temporal noise and power comparison (untuned vs tuned vs prototype CPU temporal filter; figures shared by message with os-coordinator, comparison frames kept untracked):
  - The extracted ISP tuning file (rouge-apple-fwextract-isp.service, already on main) eliminates the great majority of temporal luma and chroma noise at zero power cost.
  - Decision with os-coordinator: rely on ISP tuning files for now and hold any extra CPU temporal filter behind T1565 (possible later: a second filter, only if the owner finds the picture noisy).
- 2026-12-26T14:24Z checked: Built-in camera capture verified on bare-metal M1 with dcp-indicator privacy light active
