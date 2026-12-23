---
id: T600
title: Apple Silicon speaker protection Stage C1b, v2 lease, and Phase 2 tuning extraction (Rouge-native)
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T08:08Z
---

## Goal

Build out Rouge's own speaker protection and acoustic DSP stack on Apple Silicon, privileging our own rouge-audio-dsp service (T316) and fwextract rather than adopting speakerguardd verbatim.

Stage C1b (unblocked once T595 lands in the kernel): ship declarative Apple speaker profiles under hardware/apple/audio/profiles/ and verify real-hardware lease, revoke, owner-gone=locked, and seat-user refusal on M1.

Phase 2 (taking inspiration from speakerguardd): add support in rouge-audio-dsp for the newer Speaker Protection v2 lease interface (required on spk_v2_only chassis such as M5), extend per-machine extraction to pull speaker tuning parameters alongside firmware, and drive our own hardware-agnostic PipeWire DSP and protection pipeline (D192).

## Done when

- [ ] Stage C1b Apple speaker profiles landed and verified on bare-metal M1 with T595 UID boundary active (seat-user unlock refused, SIGKILL clamps immediately)
- [ ] rouge-audio-dsp Stage 1 signal-path fixed-ceiling v2 lease passes G1 dual-snd-aloop VM gate and G2 repeated outside security readings (v1 alsa_volume_lock dropped per S2/D405)
- [ ] Per-machine speaker tuning extraction and Rouge-native PipeWire DSP protection pipeline verified on bare-metal M1 without clipping or thermal fault

## Log

- 2026-12-23T03:24Z Owner direction (2026-12-22):
  - 'For the upstream aurora things we could benefit from: I don't want some of it, I want all of it. Everything that we can benefit from.'
  - 'And still priviledge our own solution. For things like the audio daemon, and auto brightness, we might want to just take inspiration rather than taking their code fully.'
  - 'But in many cases, it makes sense to just use their fixes/patches as is.'
- 2026-12-23T06:40Z started
- 2026-12-23T07:09Z OS coordinator: stage C1b (fc3d82c3a) is read and does not land
  - Under the newer lease the driver leaves all limiting of the volume to the service that holds it, and this service limits nothing: it renews the lease all the time. With it on, the speakers would play at full gain with no protection
  - Kept for the stage that has the sound processing in its path, where each renewal follows a block of sound that was really limited. First usable speakers stay with the older lock and the ceiling the service holds itself (stage C1a), after the soak on the real machine
  - The service stays off everywhere, and is not to be started by hand on a real Mac
- 2026-12-23T07:11Z OS coordinator: confirmed by the Mac coordinator: that service was never put in an image nor started on a real Mac
  - Next is a short design of the service that carries the sound itself, limits it, and renews the lease only after a block it has limited. I read it before any code
- 2026-12-23T07:13Z os-coordinator caught a critical hardware-safety flaw in Stage C1b (fc3d82c3a, #4048): under the v2 Speaker Protection lease, macaudio sets TAS5770 to 0 dB expecting the DSP engine in the audio signal path to perform all attenuation/limiting, whereas C1b renewed the lease on a timer with no audio limiter in the path.
  - Confirmed fc3d82c3a was never built into an image, copied to, or run on any real Mac; held outside readings and service activation.
  - Agreed with os-coordinator (#4054, #4057) to skip throwaway v1 stopgap and design option (b) directly: full signal-path DSP + limiter engine in os/services/audio-dsp renewing the v2 lease only after each limiter-processed audio block written to the hardware PCM.
  - Next: write the 5-point architecture and safety design doc for os-coordinator review before coding.
- 2026-12-23T07:18Z OS coordinator: the design of the service that carries and limits the sound is read; its shape is approved, and the limiter can be written as a library with tests, without a device
  - Seven points to settle before the part that touches a device: heat kept across restarts, repeated bursts, the amplifier controls a user can still change, what plays in a stall, the loopback in our kernel, a source for every number, fault proofs before louder steps
  - No sound on a real speaker before both outside readings and the owner's yes to that test
- 2026-12-23T07:22Z OS coordinator: the second version of the design is read and approved: every number has a source, the first stage has no headroom above 3 dB below the driver's own safe level, and each grant starts as if the speaker were hot
  - Next: the limiter as a library with its tests, then the service. Before a real speaker: both outside readings, then the owner's yes
- 2026-12-23T07:39Z Completed and verified T600 plain zero-device speaker protection limiter library on branch mac/t600-audio-dsp-v2 (commit 3310af56f, unpushed):
  - Pure std, zero-crate, zero-unsafe limiter (os/services/audio-dsp/src/limiter.rs) implementing hot-start thermal model, real-time CLOCK_BOOTTIME cooling, sliding-window worst-case burst limiting, DC-blocker + bounded EQ, attenuate-only IV-sense fail-safe, silence release, ramp_to_zero, and unforgeable ProcessedBlock / LeaseRenewalGate.
  - Verified on Linux arm64 via build/locks/heavy nice -n 15 -j 2: clippy 0 warnings, 56/56 tests pass in debug and release (44 Stage C1a + 12 new limiter/adversarial tests).
  - Next: implement the ALSA loopback (snd-aloop) + hardware PCM (pcmC<H>D1p) + v2 Speaker Protection lease engine loop, 72-rouge-apple-audio.rules isolation (without SYSTEMD_WANTS yet), and J313 Stage 1 profile (-23 dB) for os-coordinator review and both outside security readings.
- 2026-12-23T07:54Z Completed full T600 option (b) signal-path speaker protection engine and Apple J313 Stage 1 packaging on branch mac/t600-audio-dsp-v2 (commit ec52c2c64ac5767bdb55bfe880e34941ee9cbaa2, unpushed, service kept OFF):
  - Profile schema (profiles.rs): strict integer-only alsa_signal_path_lease refusing any profile without valid Layer 1 limiter ceilings, lease_ms in 10..=100, refresh < lease_ms/2, and hw_buffer_frames in 2..=4 periods.
  - Zero-crate Linux LP64 ALSA PCM + v2 lease backend (pcm_linux.rs + abi_check.c verified against <sound/asound.h> with gcc -Wall -Werror): locks snd-aloop PCM Notify=0 & fixed 48000 Hz S32_LE 2ch format, selects v2 Speaker Protection, locks Secondary route + sense/speaker switches, configures hw sw_params (stop_threshold=buffer_size=512, silence_size=boundary), clamps rate shift to +/-200 ppm, and revokes lease=0 + hw drop on teardown.
  - Single-loop engine (engine.rs): hot-start grants, ProcessedBlock + LeaseRenewalGate conditional renewals, -EBUSY route re-verify, -ETIMEDOUT lapse recovery, underrun silence release + underrun_count logging, 500 ms digital silence release with ramp-to-zero, emergency thermal cut, and SIGTERM teardown; zero pipes/sockets/shm/mmap so existing 0.5 SAFE systemd seccomp filter stays untouched.
  - Packaging: j313.json (-23.00 dB continuous & peak ceiling), 72-audio-rouge-apple.rules (strictly between 70-uaccess and 73-seat-late, matching variant-check BOUND, NO SYSTEMD_WANTS yet), CONFIG_SND_ALOOP=m, and 50-rouge-apple.conf.
  - Verified in orb -m rouge-base (heavy nice -n 15 -j 2): abi_check.c PASS, clippy 0 warnings, 66/66 tests PASS in debug & release (44 C1a + 12 limiter + 10 engine), 518 KiB stripped ELF64, udevadm verify PASS, service-check users PASS. Handed to os-coordinator for review and both outside security readings.
- 2026-12-23T07:57Z OS coordinator: ec52c2c64 received; three outside readings started (one whole for correctness, two halves for safety) and the coordinator's own reading. No sound on a real speaker before all of them and the owner's yes
- 2026-12-23T08:07Z OS coordinator: ec52c2c64 read by both outside harnesses and by me. Not ready for a real speaker.
  - At the level of the shipped profile no sample above the ceiling can leave the program: every reader agrees.
  - What comes back: the capture is never started, so nothing would play; no reserve at the speaker; the clock correction is ten times too strong; failure paths to put in one order; and the limits must be in the program, not only in its file.
  - The first stage gets smaller: one fixed ceiling, no heat model, no sense, no old volume-lock path.
  - New gate before a laptop: the real program in a VM against a loopback card that stands in for the speakers and records what they would get
- 2026-12-23T08:08Z Received os-coordinator ruling (#4407, untracked build/t600/ruling.md) from four readings (Astra, Neon x2, os-coordinator):
  - Accepted all rows (S1..S3, P1..P5, F1..F10, G1..G3): strip out Stage 2 heat/window/sense code and legacy v1 alsa_volume_lock path; compile-in strict J313 Stage 1 constant bounds (-30.00 dB starting ceiling, exact PCM geometry, lease/refresh, full control list, exact apple,j313 compatible); fix loopback capture START (P1), 1-period zero pre-fill reserve (P2), rate-shift unit 1/100000 (P3), open-time prepare (P4), control-event wake handling + read-timeout release (P5+F4), revoke+drop before log/recovery without replaying out_buf (F1/F2), PREPARE before grant (F3, verified in macaudio.c:3794), renew-only-while-queued check (F5), single fail-safe lease exit (F6), bounded error exit (F7), non-blocking/EINTR stop check (F8), gain/TLV/Sleeps + PCM_INFO + unique-card checks (F9/F9b), and DRIVERS==snd-soc-macaudio rule matching all Apple cards (F9c).
  - New gate before laptop: G1 real-program dual-snd-aloop VM test + G2 repeated outside readings + G3 owner approval for one named laptop test. Starting implementation now.
