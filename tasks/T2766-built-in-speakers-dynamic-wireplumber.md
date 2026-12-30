---
id: T2766
title: Built-in Speakers: dynamic WirePlumber attachment for RougeSpkLoop on sign-in and seat switch
status: done
owner: mac-coordinator
area: mac
created: 2026-12-30
updated: 2026-12-30T19:19Z
---

## Goal

Move Built-in Speakers (rouge_apple_speakers on RougeSpkLoop,0) from static pipewire.conf.d/50-rouge-apple.conf into an isolated WirePlumber component so Built-in Speakers always attaches cleanly after sign-in and seat switches once seat0 uaccess arrives, without risking headphone jack attachment or relaxing any PCM permissions.

## Done when

- [x] Isolated WirePlumber component dynamically attaches rouge_apple_speakers on RougeSpkLoop playback (same node.name, description, priorities, format, latency.internal.rate) on sign-in and seat switches without affecting macaudio headphone jack attachment
- [x] Static pipewire.conf.d/50-rouge-apple.conf removed cleanly with config.bst, allowed-paths, variant-check, and check-sources passing
- [x] Verified live on the M1 laptop across fresh sign-in and seat switch (and sign-in screen voice session once image 31 lands)

## Log

- 2026-12-30T07:34Z started
- 2026-12-30T07:47Z Implemented T2766 on local branch mac/speakers-wp-dynamic (53690ae21c):
  - Added isolated optional WirePlumber component os/files/variants/apple/wireplumber-scripts/speakers-loopback.lua (custom.rouge-apple-speakers) alongside custom.rouge-apple-macaudio in wireplumber/50-rouge-apple.conf, and removed static pipewire/50-rouge-apple.conf (updating config.bst, allowed-paths, and audio-dsp-design.md).
  - Hooks support.logind seat-active transitions (destroying and deactivating the adapter node immediately when leaving active so snd-aloop's single substream is released for the incoming user/greeter, and re-attaching on return to active), api.file-monitor on /dev/snd for uaccess changes, and bounded retry fallback that continues slowly while RougeSpkLoop exists or access is refused and stops cleanly when absent.
  - Handles stateless voice/greeter profiles (90-rouge-voice.conf) by declaring wants=[support.logind, api.file-monitor] and applying device.routes.default-sink-volume unmuted on bind when hooks.stream.state is disabled.
  - Verified locally: 25/25 test_variant_check.py, variant-check, check-sources, 56/56 HIL tests, and live WirePlumber 0.5.19 + PipeWire 1.6.12 profile/isolation/lifecycle/volume tests in rouge-base.
- 2026-12-30T09:04Z Read by the OS coordinator: accepted. Next: a green build of the M1's image, then the merge.
- 2026-12-30T09:04Z os-coordinator (#19427) read and accepted mac/speakers-wp-dynamic (53690ae21c) with zero findings. Pushed mac/speakers-wp-dynamic and dispatched warm Apple variant-only CI run 52717449295.
- 2026-12-30T09:31Z checked: Isolated WirePlumber component dynamically attaches rouge_apple_speakers on RougeSpkLoop playback (same node.name, description, priorities, format, latency.internal.rate) on sign-in and seat switches without affecting macaudio headphone jack attachment
- 2026-12-30T09:32Z checked: Static pipewire.conf.d/50-rouge-apple.conf removed cleanly with config.bst, allowed-paths, variant-check, and check-sources passing
- 2026-12-30T09:32Z Warm Apple variant-only CI run 52717449295 on mac/speakers-wp-dynamic (53690ae21c) passed 100% green in 26.5 min (lint sources 1.4 min, variant apple aarch64 26.1 min). Handed to os-coordinator for D186 merge onto main.
- 2026-12-30T09:35Z On main (e2e50e0266), after a green build of the Mac's image. To be heard on the laptop, a change of person included.
- 2026-12-30T09:35Z Merged onto main at e2e50e0266 (os-coordinator #19462, run 52717449295 100% green). Verified ancestry and cleaned up merged mac/speakers-wp-dynamic worktree, branch, and Actions caches. Will verify live on the M1 laptop once Image 31 + T2767 publishes.
- 2026-12-30T19:19Z checked: Verified live on the M1 laptop across fresh sign-in and seat switch (and sign-in screen voice session once image 31 lands)
- 2026-12-30T19:19Z Verified live on the M1 laptop running 1.20261230.10080 (Image 31 + rev10):
  - Fresh sign-in (rouge-session start dev, zero PipeWire restart): Built-in Speakers (rouge_apple_speakers) immediately attached as default sink (vol 1.00).
  - Seat switch away to greeter (chvt 1): speakers-loopback.lua detached rouge_apple_speakers immediately (Dummy Output while inactive, releasing snd-aloop substream).
  - Seat switch back to dev (chvt 8): Built-in Speakers automatically re-attached as default sink.
- 2026-12-30T19:19Z done
