---
id: T364
title: Bare-metal M1 hardware verification on Rouge dev image
status: in-progress
owner: mac coordinator
area: mac
created: 2026-12-21
updated: 2026-12-22T09:19Z
---

## Goal

Verify the Rouge dev image running on real M1 MacBook Air (J313, T8103) hardware with our 16 KiB Apple Silicon kernel, covering GPU acceleration, desktop play set, power/sleep, audio, Secure Enclave, and external peripherals.

Live testing runs non-destructively over USB CDC-ECM NBD without touching the internal macOS SSD, and feeds regressions and confirmations back to the OS and Kit coordinators.

## Done when

- [x] Boot 7.3.9-rouge-apple (16 KiB) with lockdown=integrity, tainted=0, zero failed systemd units, and automatic Apple SEP machine-area unlock
- [x] Confirm native V8 JIT Node.js and kit-react/Rune Honeykrisp Vulkan + rouge-compositor OpenGL ES dmabuf zero-copy on the 2560x1600 Retina panel
- [x] Verify the updated dev image play set (strip, Tasks, Demo, 60 Hz drag) and 1.5x exact/shrink display scaling on real eDP-1 DRM for the Kit coordinator
- [ ] Verify deep sleep/wake, idle power with DPMS off, speakers/mic/audio-dsp, backlight/ALS, and USB4/5K external display hotplug

## Log

- 2026-12-21T23:34Z started: Live bare-metal M1 (MacBookAir10,1 J313) non-destructive USB CDC-ECM NBD testing active on Rev 6h.
- 2026-12-21T23:34Z checked: Boot 7.3.9-rouge-apple (16 KiB) with lockdown=integrity, tainted=0, zero failed systemd units, and automatic Apple SEP machine-area unlock
- 2026-12-21T23:34Z checked: Confirm native V8 JIT Node.js and kit-react/Rune Honeykrisp Vulkan + rouge-compositor OpenGL ES dmabuf zero-copy on the 2560x1600 Retina panel
- 2026-12-21T23:34Z Verified Rev 6h (7.3.9-rouge-apple, 16 KiB pages, lockdown=integrity, tainted=0) live on M1 MacBook Air (J313):
  - Zero failed systemd units; first-boot Apple SEP (T8103/J313/sepos13, xart-guard=1) created and unlocked /dev/mapper/rouge-machine-area; diag/local_policy_digest confirmed 0400 root-only.
  - Native V8 JIT Node.js v26.15.0 works with zero --jitless; kit-react background draws 2560x1600 Retina wallpaper via Honeykrisp Vulkan 1.4.354 (libvulkan_asahi.so, 8 live dmabuf fds) into rouge-compositor (OpenGL ES on Apple M1 G13G B1, dmabuf=true, 0.45-1.18 ms/frame).
  - Reported T334 confirmation to Kit coordinator (T334 closed) and duplicate Vulkan ICD symlink layout to OS coordinator.
- 2026-12-21T23:41Z Completed Phase 1 non-destructive bare-metal M1 hardware audit on Rev 6h:
  - Power & cpuidle: 3.605 W total system power with 2560x1600 Retina display ON (brightness 140/420) and rouge-compositor + background live (SoC PMVC 0.778 W, P-cluster 0.000 W, E-cluster 0.000 W, SoC die 37.1 C); 2.021 W AC input with backlight 0/420. apple_idle/teo active (302k+ CPU PD entries), mem_sleep = s2idle [deep].
  - Apple Secure Enclave: /dev/hwrng 13.5 kB/s live entropy; Linux kernel trusted key type hardware seal (226-byte blob) and unseal PASSED; 12 SEP endpoints online, 0 unhandled messages, 0 xart_guard refusals.
  - Media & audio: FaceTime HD Camera (/dev/video0 apple-isp) streamed real 1280x720 NV12 frame (1,382,400 B) out of the box; apple-scaler and apple-jpeg v4l2 devices present; AOP 3-mic array (card3 AppleJ313Mic) captured 48 kHz audio through PipeWire; rouge-audio-dsp auto-detected apple,j313, 4 ALSA cards, and both TAS2770 thermistors (23.5 C / 24.8 C), passed --selftest, and benchmarked 0.594% CPU (168x realtime) on J313.
  - GPU & I/O: Honeykrisp Vulkan 1.4.354 vkCreateDevice + waitIdle PASS on Apple M1 (G13G B1) (GRAPHICS|COMPUTE|TRANSFER|SPARSE); both Thunderbolt/USB4 domains (0-0, 1-0) and both TPS6598x PD controllers online; Apple SPI keyboard/trackpad, display backlight (apple-panel-bl), and kbd_backlight verified.
  - Remaining bring-up gaps identified: (1) Wi-Fi (BCM4378), Bluetooth (BCM4378), and ALS (aop-sensors-als) need the machine's own firmware (T462); (2) macaudio speakers await Stage C / T434.
- 2026-12-21T23:55Z checked: Verify the updated dev image play set (strip, Tasks, Demo, 60 Hz drag) and 1.5x exact/shrink display scaling on real eDP-1 DRM for the Kit coordinator
- 2026-12-21T23:55Z Verified Rev 6i (ghcr.io/rougeos/rouge-dev:c44922df + 7.3.9-rouge-apple + Stage B hardened keeper 97127a1c) live on bare-metal M1 MacBook Air (J313):
  - Booted cleanly in 53.7 s with zero failed systemd units; Stage B hardened rouge-machine-secret-apple created and unlocked /dev/mapper/rouge-machine-area on first boot (boot-state=none, T8103/J313/sepos13, xart-guard=1).
  - rouge-session start dev auto-selected scale 2.0 from eDP-1 EDID (286x179 mm, 227 PPI) on OpenGL ES Apple M1 (G13G B1) (GPU) with dmabuf=true; steady 60.00 Hz pacing at 0.245-0.522 ms/frame, 0 overdue wakes.
  - Full play set live: background, dev-strip, painter, Tasks (io.rouge.Tasks), and Demo (io.rouge.Demo) all mapped and rendered crisply via Honeykrisp Vulkan 1.4.354 + dmabuf zero-copy.
  - Verified rouge-session scale dev 1.5 exact, then 1.5 shrink, then default (2.0) on real eDP-1 DRM: zero DRM/EGL errors, clean buffer recreation and filter transitions, zero seams; captured and visually verified all three 2560x1600 screenshots.
  - Reported full play-set and scale 1.5 exact/shrink results (plus two real-hardware startup timing observations) to Kit coordinator.
- 2026-12-22T03:39Z Swapped trial compositor c4222a49 into /run/ on the live M1 laptop (runtime drop-in only, /usr untouched) at scale 1.75 with gain=0.0833 v_half=0, Apple SPI Trackpad tap-to-click/tap-and-drag/natural-scrolling/disable-while-typing active, and dark-mode Tasks, Demo, Files, and Messages running.
- 2026-12-22T09:19Z Completed Linux 7.4.0 regression pass + live Wi-Fi, Bluetooth, and Touch ID bring-up on bare-metal M1:
  - Power & thermal: s2idle [deep], apple_idle/teo, 3.71 W AC power with 2560x1600 desktop live (battery 100%).
  - Media & I/O: camera, hardware video encoder, scaler/JPEG, 4 ALSA cards, Thunderbolt/USB4, Type-C PD, and display/keyboard backlights all online.
  - Rootless Podman (T215/D198): verified on 16 KiB pages as dev (podman 6.2.1, cgroup=v2, rootless=true, oci=crun, graph=overlay).
  - Shown live once the machine's own firmware is staged under firmware_class.path: Wi-Fi (2.4/5 GHz scan), Bluetooth (BLE discovery), and the Touch ID sensor all come up cleanly. Tracked in T462 and T463.
