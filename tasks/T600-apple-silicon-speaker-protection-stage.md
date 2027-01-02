---
id: T600
title: Apple Silicon speaker protection Stage C1b, v2 lease, and Phase 2 tuning extraction (Rouge-native)
status: done
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2027-01-01T21:46Z
priority: high
---

## Goal

Build out Rouge's own speaker protection and acoustic DSP stack on Apple Silicon, privileging our own rouge-audio-dsp service (T316) and fwextract rather than adopting speakerguardd verbatim.

Stage C1b (unblocked once T595 lands in the kernel): ship declarative Apple speaker profiles under hardware/apple/audio/profiles/ and verify real-hardware lease, revoke, owner-gone=locked, and seat-user refusal on M1.

Phase 2 (taking inspiration from speakerguardd): add support in rouge-audio-dsp for the newer Speaker Protection v2 lease interface (required on spk_v2_only chassis such as M5), extend per-machine extraction to pull speaker tuning parameters alongside firmware, and drive our own hardware-agnostic PipeWire DSP and protection pipeline (D192).

## Choice

May we run a 5-minute step-by-step loudness test on your M1 MacBook Air's built-in speakers — and, only if every step passes cleanly, raise the default M1 MacBook Air speaker cap from today's quiet limit (0.1% of full amplifier power) up to about 2.5x to 3x louder to the ear (1.6% of full amplifier power)?

Why this is being asked:
Earlier you noted that music and games on the M1 MacBook Air's built-in speakers are still too quiet. Today our speaker-protection program caps output at -30 dB (about 0.1% of full amplifier power, where 0 dB is full power) so the small speaker coils cannot overheat or tear.

What is already done (not being decided here):
- We built a stronger software safety limiter that smooths out sudden volume spikes, removes deep bass that can over-stretch the speaker cones, estimates speaker heat across pauses and program restarts so repeated loud bursts cannot sneak past it, and runs a separate final checker that mutes audio immediately if any limit is crossed.
- Two independent reviews, software-only simulated audio tests, and a full 10-minute stability soak on your M1 MacBook Air at today's -30 dB limit have all passed with zero stops, lapses, or errors. Nothing louder has been turned on yet: your laptop and our M1 MacBook Air builds are still capped at -30 dB.

What the test involves on your M1 MacBook Air, and the risk:
- This is your only M1 MacBook Air. Right now, our safety limiter estimates speaker heat in software rather than reading live speaker temperature during playback (automatic live temperature protection is the next piece of work we are finishing).
- Worst-case risk: if an unseen software bug let loud, sustained audio slip past both the limiter and its final checker, it could overheat or permanently damage your laptop's built-in speakers.
- How we run the test (about 5 minutes over SSH while you are near the laptop to listen for any buzzing or distortion):
(1) We play short test tones and step up in four small stages: -24 dB, -20 dB, -18 dB (both brief peaks and sustained power at each stage), and finally -15 dB for brief peaks while sustained average power stays capped at -18 dB (1.6% of full amplifier power, roughly 2.5x to 3x louder to the ear than today).
(2) Between steps, we take a manual reading from the speaker amplifier's built-in electrical sensor to measure the speaker coil's resistance (copper wire resistance rises predictably as it heats up; this manual check between steps works today even though automatic live control during playback is not ready yet).
(3) Stop rule set in advance: if measured coil resistance rises by more than 15% above its cold starting reading (roughly +38 °C of coil warming, well below damage limits), or if you hear any buzzing or distortion, or if the final checker mutes audio, we stop immediately, restore today's -30 dB cap, and report what happened.
(4) Only if all four steps pass cleanly would we raise the default cap in our M1 MacBook Air builds to -15 dB brief peaks / -18 dB sustained while automatic live temperature protection is finished and verified.

1. Approve the stepped test on your M1 MacBook Air (and raising the M1 MacBook Air default cap to -15 dB peaks / -18 dB sustained only if all four steps pass cleanly). Gives noticeably louder built-in speakers soon, accepting the small risk of relying on software heat estimation before automatic live temperature protection is ready.
2. Keep the -30 dB cap until automatic live temperature protection is finished, reviewed, and tested. Avoids any extra risk from relying on software-only heat estimation on your only M1 MacBook Air, at the cost of keeping built-in speakers at today's quiet volume until automatic live protection is ready.

Lean: 1

## Answer

- 2027-01-01T21:44Z wrote: Haven't we built close-loop limiter since then? Let's make sure to combine redundant tasks.

## Thread

- 2026-12-23T14:17Z agent: Thank you. The Mac coordinator starts now.
  - First a few checks with no sound. If one fails, nothing plays and you read it here.
  - Then one soft tone of 3 seconds, alone. Please write here how it sounded: clean, a click, a crackle, or nothing.
  - After a clean tone: one minute of steady sound, a few short bursts, then the headphones in and out.
  - A line here says when the first sound is about to come, and how to stop it.
- 2026-12-23T14:19Z agent: Silent checks passed (kernel lease uid=853 verified, non-853 refused with EPERM on Speaker Protection/Volume Unlock/Crossover, -30.00 dB ceiling loaded, Built-in Speakers ready).
  - Starting Step 1 now: a single 3-second soft 440 Hz tone at -36 dB, stopping right after. If anything sounds wrong, hold the power button to cut power immediately.
- 2026-12-23T14:20Z agent: Stopped before playing any sound (nothing was unlocked or played, and the laptop is cleaned up).
  - Our startup safety check refused to start because the real speaker volume control has another range than our profile for this laptop expects. Per our safety rule we stopped immediately on the first error — no need to wait next to the laptop right now. I am checking the exact hardware volume range and coordinating the fix with the OS coordinator before asking again.

## Done when

- [x] Stage C1b Apple speaker profiles landed and verified on bare-metal M1 with T595 UID boundary active (seat-user unlock refused, SIGKILL clamps immediately)
- [x] rouge-audio-dsp Stage 1 signal-path fixed-ceiling v2 lease passes G1 dual-snd-aloop VM gate and G2 repeated outside security readings (v1 alsa_volume_lock dropped per S2/D405)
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
- 2026-12-23T09:48Z Implemented all four-reading ruling rows (S1..S3, P1..P5, F1..F9c) on mac/t600-audio-dsp-v2 and updated os/tests/audio-dsp-guest.py (AD2) plus hardware/apple/docs/audio-dsp-design.md.
  - S1..S3: Stage 1 slimmed to one fixed -30.00 dB ceiling + 20 Hz DC blocker; legacy alsa_volume_lock path removed; compiled-in J313_MODEL_BOUNDS enforced in binary.
  - P1..P5, F1..F9c: loopback capture START on prepare, O_NONBLOCK partial-transfer handling, control-event drain without false timeouts, F1..F9c fail-safe teardown and driver-wide 72-audio-rouge-apple.rules; clippy 0 warnings, 23/23 tests pass debug & release.
  - F10 live M1 getfacl proof passed on 7.4.0-rev2 with active dev seat0 session before and after VT switch (tty3 -> tty2 -> tty3): pcmC1D1p and pcmC1D2c hold root:rouge-audio-dsp 0660 with zero user:dev ACL (EACCES), while controlC1 and pcmC1D0p/D0c retain user:dev:rw-.
  - G1 dual-snd-aloop VM gate caught two real bugs on 7.4.0-rev2: aloop.c PCM Rate Shift 100000 inverse sign (byte_pos divides by rate_shift, so <100000 runs faster and >100000 runs slower) and 10.67 ms (1024-frame) ring reserve hitting scheduling-jitter underruns during 600s soak (13 underruns under host load ~10, with D0p->D0c latency 25.8 ms). Raised hw_buffer_frames to 2048 (1024-frame = 21.33 ms midpoint reserve, F5 write-age cap kept at 25 ms < 33 ms) and re-running the full 600s G1 gate now.
- 2026-12-23T10:42Z OS coordinator: G1's clean ten minutes move to the lab PC, which is idle and has the same kernel, since this Mac's load (37 to 42) disturbs a virtual machine. The Mac coordinator hands over the program and one script; I read it and run it
- 2026-12-23T10:51Z Prepared G1 lab bundle under build/t600/g1-lab/ for os-coordinator to run on the idle 24-core x86_64 lab PC from signed commit 24299b3392c5d773c03c841852f8bfcde0c60150 (mac/t600-audio-dsp-v2).
  - arm64 verification: clippy 0 warnings, 23/23 tests pass debug & release, 518 KiB stripped ELF64; 541.9 s continuous soak on 7.4.0-rev2 recorded 52,016,128 samples with 0 underruns and max_abs=67909395 <= 67909395 before host load spiked to 36..63.
  - x86_64 verification: rustc 1.100.1 (Bookworm glibc, forward-compatible with RougeOS glibc 2.44), 23/23 release tests pass on x86_64, 533 KiB stripped ELF64.
  - Hardened runner build/t600/g1-lab/run-g1-lab.py smoke-tested 8/8 PASS in a non-Apple 7.4.0-rev2 VM (uid=rouge-audio-dsp, CapEff=0, exact rouge-audio-dsp.service seccomp/cgroups/DevicePolicy via ephemeral unit file, BindReadOnlyPaths DMI override, underruns=0, f5_denials=0, delay=35.5 ms, clean snd-aloop unload and unit/tmpdir removal).
  - Sink latency reporting for A/V sync: WirePlumber sets latency.internal.rate = 1536 (32.0 ms at 48 kHz, verified present in RougeOS libspa-alsa.so) on the RougeSpkLoop ALSA sink so PipeWire publishes the downstream delay in SPA_PARAM_Latency.
- 2026-12-23T11:04Z Coordinator: G1 passed on the lab PC (x86_64, 7.4.0, idle), the ten minutes and the one minute before it, 8 checks of 8 each, on commit 24299b339 (the program's checksum compared with the Mac coordinator's).
  - Ten minutes: 58,265,088 samples recorded at the speaker's end, 0 underruns, 0 refused renewals, loudest sample 67,909,395, which is the ceiling itself (-30.00 dB); first sound after 49.7 ms, delay 29.9 ms.
  - Stopped for 100 ms and for 5 s, stopped source, SIGTERM and SIGKILL in a loud block: silence, the lease given up, no old sound.
  - Nothing was left behind: the loopback module, the unit and the files are gone, the session's sound is back.
  - In the middle the office network dropped for a minute; the test went on, and its output was read from its pipe afterwards.
  - G2 started: the program as a whole goes to one outside reader, in two halves to the other.
- 2026-12-23T11:04Z G1 dual-snd-aloop 10-minute gate PASSED on the idle 24-core x86_64 lab PC (os-coordinator #5056, commit 24299b3392c5d773c03c841852f8bfcde0c60150):
  - One-minute quick mode: 8/8 PASS (0 underruns, 0 F5 denials, 6,427,648 samples, delay 30.8 ms).
  - Full 600s gate: 8/8 PASS, duration_s=600, underruns=0, f5_denials=0, total_samples=58,265,088, max_abs=67,909,395 <= limit 67,909,395 (-30.00 dB), delay_ms=29.9, recording_sha256=b4a21d6bdc2f5f26... (clean teardown, nothing left behind).
  - Paired with arm64 verification on the same commit: clippy 0 warnings, 23/23 tests debug & release, 541.9s continuous soak on 7.4.0-rev2 (52,016,128 samples, 0 underruns, max_abs=67,909,395).
  - G2 outside readings are now running (whole 206 KB program to Astra + two overlapping halves to Neon); commit 24299b339 stays frozen until the unified G2 list returns. No sound on real speakers before G2 + G3.
- 2026-12-23T11:12Z Coordinator: G2, two of three outside readings in, judged against the kernel driver by the coordinator.
  - The ceiling holds: no way found for a sample above -30 dB.
  - A real fault: the check of how old the sound is, before the lease is renewed, always reads about zero, so a program stopped for 33 ms still renews; and a sound taken before a stop can be played after it. No danger to the speakers (the ceiling and the 100 ms lease stand), but against the rule.
  - Five findings fall away because the driver itself ends the lease, fades and stops when the program dies or lets go.
  - One list sent to the Mac coordinator: nine things to change, three to take out, three checks to write first. Then G1 again.
- 2026-12-23T11:15Z Coordinator: the third reading (the device layer) is in. It names the same fault of age, adds four small points and three things to take out, and finds nothing against the ceiling. The list to the Mac coordinator is complete
- 2026-12-23T11:26Z Received complete G2 ruling (os-coordinator #5094, #5115; build/t600/g2/ruling.md: R1-R11, T1-T6, C1-C4). Ceiling holds (-30.00 dB); main fix is single capture-timestamp freshness (R1) + capture restart on non-silence releases (R2) + exact tas2770/macaudio TLV/range constants (R7) + shorter codebase (T1-T6).
  - Completed C4 live test on 7.4.0-rouge-apple + PipeWire 1.6.11 + WirePlumber 0.5.19 with dev seat0:
  - Caught two real issues: (1) alsa-lib opens controlC* during snd_pcm_open, so denying uaccess on RougeSpkLoop controlC* blocked playback; (2) PipeWire spa/plugins/alsa/alsa-udev.c check_access() drops an entire card when any pcmC* node returns EACCES (hiding both RougeSpkLoop and AppleJ313 headphone jack).
  - Verified clean fix live without relaxing any PCM isolation: keep all raw speaker/sense/loopback-capture PCMs strictly TAG-='uaccess' (EACCES for dev), grant TAG+='uaccess' on RougeSpkLoop controlC* while rouge-audio-dsp holds ELEM_LOCK on both PCM Notify and PCM Rate Shift 100000, and expose Built-in Speakers via a static PipeWire api.alsa.pcm.sink (hw:RougeSpkLoop,0, latency.internal.rate=1536) in pipewire.conf.d/50-rouge-apple.conf. Live pw-cat -p as dev delivered 32 non-zero S32_LE periods (max_abs=1073741824) cleanly to pcmC2D1c.
  - Delegated C1/C3 test-first + R1-R11 + T1-T6 + C2 (numbered blocks + 200x random 26-120 ms SIGSTOP) + C4 rule/lock update in build/worktrees/audio-dsp-v2.
- 2026-12-23T11:26Z Coordinator: the Mac coordinator tried the sound rules with the person's own PipeWire (check C4), and it found two faults before anyone could hear them.
  - The loopback card was hidden from the session, as its control node was closed. It is opened, and the service locks the two controls that matter.
  - PipeWire drops a whole card when one of its nodes is closed to it, so the headphone jack would have gone with the speakers. New check C5: with the rules on, headphones and their microphone behave as today. The rules and the service stay off until it passes
- 2026-12-23T11:37Z Proved C5 Option 1 live on M1 (7.4.0-rouge-apple + PipeWire 1.6.11 + WirePlumber 0.5.19):
  - With pcmC1D1p (raw speakers) and pcmC1D2c (IV-sense) strictly EACCES for dev seat0, a 45-line WirePlumber Lua component (/usr/share/wireplumber/wireplumber.conf.d/50-rouge-apple.conf -> /usr/share/rouge/variants/apple/wireplumber/macaudio-acp.lua, both already permitted by variant-check) attaches SpaDevice('api.alsa.acp.device') dynamically for any card with alsa.driver_name == 'snd_soc_macaudio'.
  - Live wpctl status + pw-dump confirmed full ACP device with Headphones sink, Headset Microphone source, live jack-detection routes (analog-output-headphones, analog-input-headset-mic), and full profile switching — zero PipeWire patches, zero hardcoded card indices, zero PCM isolation relaxation.
- 2026-12-23T11:38Z Coordinator: C5's first half answered by the Mac coordinator, tried on the machine with the sound rules on.
  - The headphone jack and its microphone appear with their profiles and plug detection, while the raw speaker and sense devices stay closed. No patch to PipeWire, no device opened.
  - How: a short WirePlumber component of ours makes the card's device by its driver's name.
  - Before C5 is checked: a real plug and unplug during playback, the speakers as the default with nothing plugged in, the saved volume after a new sign-in, a restart of WirePlumber and a sleep with the device there exactly once, and the rest of the sound unharmed if the component fails.
  - The rules stay off until G2, C5 and the owner's yes
- 2026-12-23T11:38Z Logged os-coordinator #5313 acceptance of C5 Option 1 and its 6 verification criteria (unplugged default to Built-in Speakers, live plug/unplug routing for headphones + headset mic, persisted volume/routes across sign-in, restart/sleep/late-card single-instance dedup, minimal card discovery, optional component load).
- 2026-12-23T11:51Z Implemented complete G2 ruling (R1-R11, T1-T6, C1-C4, Astra 14) on mac/t600-audio-dsp-v2 at SSH-signed commit 434afad977a8fe5754a4e545c80a178cae4e1b81 (parent 24299b339, unpushed):
  - Test-first failures confirmed on unmodified 24299b339 before fixes: C1 failed (lease written for 26 ms stale block after AfterRead jump) and C3 failed (persistent capture timeouts while active looped instead of exiting Err).
  - src/*.rs shrank by -366 lines / -12,982 bytes (5,065 -> 4,699 lines; 187,928 -> 174,946 bytes).
  - Verified arm64: clippy 0 warnings, 28/28 tests PASS debug & release (including 60 C1 jump subcases + C3 + R2/R3/R8/R10), abi_check.c PASS, stripped release binary 530 KiB (sha256 b9439d309017...).
  - Verified x86_64: 28/28 release tests PASS, stripped release binary 537 KiB (sha256 49c699a214bb...) + updated run-g1-lab.py (C2 numbered 12 kHz BPSK blocks + 200x random 26-120 ms SIGSTOP + exact tas2770/macaudio TLV/ranges) staged in build/t600/g1-lab/ for os-coordinator lab PC rerun.
- 2026-12-23T12:00Z Coordinator: the changed program (434afad97) read whole against the list, and run on the lab PC. R1 to R11, T1 to T6 and C4 are done as asked.
  - The first run stopped at the new check of 200 random pauses. Measured: the check was wrong and not the program. The 'old' sound had been in the speaker's queue when the pause began and was played on time, before any silence.
  - With the check corrected: all 9 parts pass, 200 of 200 pauses, no block of sound missing in the playback, never above the ceiling.
  - Sent back, small: the check's correction, a count of missing blocks, a late block counted as a stall like the others, and two edges of the error handling.
  - Then the ten-minute run and one outside reading of the difference
- 2026-12-23T12:18Z Implemented all 4 os-coordinator #5424 follow-ups at 5427cb31178940d7cc94f0c577e14faf0d4808b8 (parent 434afad97, mac/t600-audio-dsp-v2, SSH-signed):
  - C2 silence-ordering fix + loud modprobe -r cleanup failure + WirePlumber header note in g1_dual_loopback.py & run-g1-lab.py.
  - Whole-soak missing_blocks tracking asserting 0 across all continuous soak blocks.
  - Stale-block drops counted as stalls (record_stall + log line) across all 5 freshness checks.
  - PcmWriteError::TimedOut counted as a bounded stall; acquire_new_grant revokes lease on Interrupted.
  - Verified 30/30 tests PASS (debug & release on arm64, release on x86_64), clippy 0 warnings; rebuilt build/t600/g1-lab/rouge-audio-dsp (sha256 18dab84aa96ff34a7aa8c988723d2edd622b8510f6bedd64bf4ceadfe3bca3e2), run-g1-lab.py, and j313.json. Notified os-coordinator for full 600s lab soak + outside diff reading.
- 2026-12-23T12:28Z Committed C5 Option 1 PipeWire + WirePlumber + jack-only UCM2 files at 2fa9a1a5d0fd5396603ee2d0534800fe2e1277e4 (parent 5427cb311, mac/t600-audio-dsp-v2, SSH-signed):
  - PipeWire static Built-in Speakers sink (hw:RougeSpkLoop,0, latency.internal.rate=1536, nofail).
  - Optional WirePlumber macaudio-acp.lua via virtual wants loader (dedup against monitor.alsa, use-ucm=false probe, 3 s rescan, stable alsa_card.rouge_apple_<id>).
  - Jack-only AppleJ313 UCM2 profile (Headphones + Headset on Primary D0p/D0c, zero Speakers route on D1p) + minimal Syntax 6 ucm.conf.
  - Verified live on bare-metal M1 (zero audio played, zero speaker lease/unlock): F10 PASS, unplugged HiFi:no with Built-in Speakers default, volume 0.42 persisted across full systemd --user PipeWire+WirePlumber restart, MACAUDIO_COUNT=1, UCM_FATAL_COUNT=0, broken-Lua optional load kept WirePlumber active, and all 8 paths pass variant-check BOUND + allowed-paths.
- 2026-12-23T12:33Z Coordinator: the sound protection's check on the test PC passed whole at full length (nine of nine: ten minutes without a gap, 200 random pauses, never above the limit).
  - The second outside reading is done and ruled on: five small changes to the program, one to the sound routing. After them I read the difference and run a short check; then the owner is asked about the first sound on the real speaker
- 2026-12-23T12:34Z Full 600s G1 lab soak PASSED 9/9 at 5427cb311 (0 underruns, 0 missing blocks, 0 stale renewals, 200/200 pauses, max sample = ceiling exactly; receipt in build/t600/g1-lab-r3/full.txt) and os-coordinator sent final combined list (#5745, no third outside reading):
  - A: 5 small engine fixes + remove unused consume_block_for_renewal (each with fake-backend test).
  - C: C5 (2fa9a1a5d) approved whole with all 6 new allowed paths; add 20-pass cap + 1 log line to 3 s rescan loop.
  - Dispatched A to T600 engineer; will commit C on top and return both hashes for final short G1 (60s/50 pauses) and owner G3 approval.
- 2026-12-23T12:51Z Committed final #5745 Section A and Section C fixes on mac/t600-audio-dsp-v2 (SSH-signed, unpushed):
  - Section A (913e543042622fbe643e85494e5dc9a5d224ec48): unlock lease control first in safe_shutdown, keep st.granted marked until revoke succeeds, pass block_deadline_ns into write_hw_period, raise STEADY_STEPS_TO_CLEAR_XRUN to 12 and count renewal failures as stalls, remove immediate route retries and unused consume_block_for_renewal. Verified 35/35 tests PASS on arm64 (debug & release, clippy 0 warnings) and x86_64 (release); rebuilt build/t600/g1-lab/rouge-audio-dsp (sha256 010e8075972abedd9cb2d2d387ffda94b6ca590d3b061132cec268221df0342e).
  - Section C (fefad1ff9a195596bc5424a5f0d445f32558456c): cap 3 s WirePlumber macaudio rescan timer at MAX_RESCAN_PASSES = 20 with a single log line on stop.
  - Sent both hashes to os-coordinator for diff reading, short G1 (60s / 50 pauses), and owner G3 approval.
- 2026-12-23T12:55Z Coordinator: the last two changes (913e54304, fefad1ff9) are read and approved. The short G1 on the lab PC passed, 9 of 9: 60 s, 200 random pauses, no underrun, no old block, never above the limit, first sound after 40 ms. Next: the owner's yes for one test on the real speaker, asked once the test's steps are written here
- 2026-12-23T12:56Z G3 bare-metal M1 (J313) staged soak plan (for owner approval; nothing plays until owner approves):
  - 1. What is on the laptop, how it gets there, and what stays afterwards:
  - Laptop stays booted on its existing read-only main image (253cc2fe, 7.4.0-rouge-apple rev2, USB-NBD with systemd.volatile=state; internal disk untouched).
  - Staged into RAM only (/tmp, /run, volatile /etc) over SSH: arm64 rouge-audio-dsp from 913e54304 (530 KiB, sha256 8215a59a20af36019b25fa682ef4055f13009cc1a11c643ff68e18dc9dbf0888), j313.json (-30.00 dB ceiling, sha256 07a03a6adcadfc3c710e2d76b10b6763c2fb5746b7b254c865157740a1cd045e), and C5 drop-ins from fefad1ff9 (udev, PipeWire, WirePlumber, jack-only UCM2), with snd-aloop loaded in memory.
  - Service runs as dedicated UID/GID 853 (rouge-audio-dsp) with zero capabilities in a transient hardened systemd-run unit.
  - Afterwards: transient unit stops, snd-aloop unloads, and all temporary files are removed; nothing persists on disk and speakers return to locked state.
  - 2. Steps in order, duration, and loudest possible level:
  - Nothing in this test exceeds the compiled-in -30.00 dB ceiling (3.16% linear amplitude, ~0.1% of full power; quiet room level).
  - Step 1 (15 s, silent): verify F10 permissions (seat user gets EACCES on AppleJ313 D1p/D2c and RougeSpkLoop D1c/D0c/D1p), start rouge-audio-dsp, verify Speaker Protection mode, exact tas2770 TLV/ranges, Secondary mux, control locks, and 0 ms lease while silent.
  - Step 2 (3 s, max -36 dB): play a gentle 440 Hz sine at -6 dBFS input through PipeWire Built-in Speakers to verify clean quiet audio, click-free start/stop, and idle lease release after 500 ms.
  - Step 3 (60 s, max -30.00 dB): continuous 0 dBFS stereo test signal through PipeWire Built-in Speakers (hard-clamped to -30.00 dB), checking steady playback, 0 underruns, and 0 stale renewals.
  - Step 4 (10 s, max -30.00 dB brief bursts): SIGTERM mid-tone (immediate silence, exit 0) and SIGKILL mid-tone (kernel closes controlC1 and revokes lease immediately).
  - Step 5 (optional, ~30 s when owner is at laptop, C5 #2): plug/unplug 3.5 mm headphones during playback + short notification sound to verify auto-routing, safe initial headphone volume, and complete notification playback.
  - 3. What the owner listens for vs what the coordinator reads automatically:
  - Owner: quiet, clean, steady audio at -30 dB with no sudden loudness jump, harsh distortion, buzz, DC thump, or loud pops on start/stop, immediate silence on kill, and (Step 5) clean headphone switch, safe initial volume, and intact notification sound.
  - Coordinator (live over SSH): rouge-audio-dsp stderr/journal (underruns, stalls, lease lapses, exit status), kernel dmesg (macaudio grant/withdraw/ramp-down/timeout logs), ALSA control readbacks, PipeWire/WirePlumber state, and SMC thermal sensors.
  - 4. What ends it, automatic safety if the program dies, and silencing by hand:
  - Stops immediately on any owner-reported distortion/loudness, any unexpected macaudio dmesg warning/timeout, any underrun/stall error, or crash (the daemon itself exits after 5 consecutive stalls).
  - If rouge-audio-dsp crashes or receives SIGKILL, kernel fd close on controlC1 immediately triggers macaudio_spk_unlock / __macaudio_spk_floor (closes start gate, ramps TAS5770 amps down to mute, stops DMA). If frozen (SIGSTOP), the kernel 100 ms lease timer expires and runs the same mute/ramp-down automatically.
  - Silence by hand: mute/volume-down key, SSH systemctl stop / pkill -9 rouge-audio-dsp, or 5 s power-button hold.
  - 5. Honest residual speaker risk at -30.00 dB and what is only known from fakes/virtual cards:
  - Residual risk: at -30.00 dB (~0.1% power) with the kernel ADT gain_policy cap and 20 Hz DC blocker, thermal or mechanical coil damage risk is negligible; remaining low-probability risks are audible pops/clicks on stream start/stop or an unexpected real-DMA interaction in macaudio (still bounded by the 100 ms kernel lease timer and ADT gain cap).
  - Proven only on fake backends / dual snd-aloop so far: real macaudio DMA jitter and SNDRV_PCM_IOCTL_DELAY drift vs snd-aloop hrtimer rate shift; real TAS5770 hardware ramp-up/ramp-down acoustics on grant, release, SIGTERM, and SIGKILL; live macaudio lease renewals during real hardware playback; physical 3.5 mm jack plug/unplug routing (C5 #2), short notification latency, and initial headphone volume.
- 2026-12-23T12:56Z asked: May we play the first sound through the MacBook's own speakers? This is the first time our speaker protection drives the real speakers. The program passed all its tests on virtual sound cards, two outside reviewers read it, and their findings are fixed. The next step can only be done on the laptop. What you would hear, about 65 seconds of sound in all, at the level of a quiet room: - a soft tone for 3 seconds; - a steady test sound for one minute; - a few short bursts, where we stop or kill the program on purpose: the sound must end at once. How loud it can get: the program cannot go above -30 dB, about 0.1% of the speakers' full power, and the kernel has a limit of its own behind it. If something goes wrong: the test stops at the first error. If the program crashes, the kernel mutes the speakers at once; if it freezes, within a tenth of a second. The risk, plainly: at this level, damage to the speakers is very unlikely. A click or a pop when the sound starts or stops is possible. What nobody has seen yet is how the real sound hardware behaves with our program; that is what this test is for. What stays on the laptop: nothing. It runs from memory, and the internal disk is not touched. It helps if you are next to it: only a person can hear a crackle or a sudden jump. With you there we would also plug headphones in and out, half a minute more. I recommend yes, with you next to it. (1: Yes, with me next to it: I say in the thread when I am ready (Recommended); 2: Yes, run it without me, and leave the headphones for later; 3: Not yet)
- 2026-12-23T14:16Z answered: option 1 (Yes, with me next to it: I say in the thread when I am ready (Recommended))
- 2026-12-23T14:17Z answered: option 1 (Yes, with me next to it: I say in the thread when I am ready (Recommended)); I'm ready. Go.
- 2026-12-23T14:17Z OS coordinator: the owner said yes to the first sound on the laptop's own speakers, with one condition: next to it, and only after writing in this task's thread that it can begin.
  - Until that message from the owner is in the thread, nothing plays: no tone, no short trial, no 'silent' unlock of the speakers.
  - The yes covers the test as asked and nothing more: about 65 seconds at the level and with the limits written in the question, then the headphones in and out. A louder level, a longer run or a second try after an error is a new question.
  - The test stops at the first error, and what was heard is written down here in the owner's words.
- 2026-12-23T14:17Z OS coordinator: the owner's start word is on the task (14:17Z): "I'm ready. Go." The Mac coordinator has it. The silent checks come first, then the 3-second tone alone, then the owner's word on how it sounded, then the rest.
- 2026-12-23T14:20Z G3 Step 1 stopped cleanly before any sound or speaker unlock (zero audio played, full cleanup completed):
  - Silent preflight passed: speaker_protection_uid=853 verified, non-853 (uid 1000) refused with EPERM on Speaker Protection / Speaker Volume Unlock / Speaker Protection Crossover, F10_PASS, Built-in Speakers default sink ready.
  - Startup fail-closed check refused to proceed before granting lease: the program ended by itself, because the real volume control has another range than the profile expects.
  - Zero speaker unlock taken (dmesg confirms no grant); per #6373 safety rule, stopped immediately with no retry and cleaned up all volatile staging.
- 2026-12-23T14:22Z OS coordinator: the first try ended before any sound, by the program's own check, as it should.
  - Cause: the program expected the volume control as it is while the speakers are locked. In protected mode the driver opens its range and holds the amplifiers at a fixed level. The fake sound card of our tests had the same wrong value, and I had read and approved it.
  - Next: the value corrected, the fake card made to behave like the driver, every other assumption checked against the driver's source, and a silent run on the laptop that prints all differences at once.
  - Then a new question to the owner. It corrects one sentence of the first: the limit of -30 dB is our program's alone. The kernel caps the amplifiers' gain and cuts the sound when the program dies or stalls.
- 2026-12-23T14:45Z Completed all 5 pre-G3 items from os-coordinator (#6388) at unpushed commit 7d191beb86f91a262397040edbcd706eadfab83b on mac/t600-audio-dsp-v2 (0 lines changed in limiter.rs or engine.rs):
  - Updated compiled speaker volume range to the driver's open lease-mode range, added startup floor check and post-first-grant operating-gain check (revokes and exits on mismatch), and added silent --check mode accumulating all startup diffs without ever granting a lease.
  - Upgraded fake card and G1 harness to model the driver's locked-to-open transition, floor/operating-gain states, and EPERM write refusal, plus pre-soak contract checks (37/37 tests PASS on arm64 debug/release and x86_64 release; clippy 0 warnings).
  - Ran silent --check live on the M1 as uid 853 (zero lease granted, zero sound played, full cleanup): check ok (profile=j313, 0 differences), 45 ms runtime, 5.9 MiB peak memory.
  - Handed unpushed commit, driver audit table (build/t600/driver-table.md), live silent check result, and fresh x86_64 lab staging to os-coordinator for short G1 rerun and updated G3 question.
- 2026-12-23T14:46Z OS coordinator: the corrected program and the table of every assumption against the driver are read. The values are right and the silent run on the laptop found no difference.
  - One change is asked before the owner's question: the silent check is a copy of the real start, so the two could drift apart. They become one piece of code.
  - Then the lab test once, and a new question for the owner's morning.
- 2026-12-23T15:00Z Unified open() and --check into a single open_and_check() + teardown_handles() path in os/services/audio-dsp/src/pcm_linux.rs at unpushed commit 20e1ac25e9d1511f1dc19a5b0a26f4c26d5af603 (parent 7d191beb86f9, net -216 lines, 0 lines changed in limiter.rs or engine.rs; typed inspect_gain_control TLV result):
  - Verified 37/37 tests PASS (arm64 debug+release, x86_64 release), clippy 0 warnings.
  - Live silent --check on the M1 as uid 853 (zero lease grant, zero sound, full cleanup): check ok (profile=j313, 0 differences), 46 ms runtime, 3.9 MiB peak memory.
  - Handed unpushed commit and refreshed x86_64 lab staging to os-coordinator for short G1 rerun and morning G3 question.
- 2026-12-23T15:03Z asked: May we try the first sound through the MacBook's own speakers again? Your first yes was used up without a sound. The program checks the laptop before it plays anything, and it refused: one value we expected of the speakers' volume control was wrong. Our test's pretend sound card had the same wrong value, so no test had shown it. What changed since: - the value is right, and every other value the program expects was compared with the driver's code, line by line; - the program has a silent check now, which is the same code as a real start. It ran on the laptop and found no difference; - the pretend sound card behaves like the real driver, and the whole test passed again on the lab PC. The sound never went over the limit, and it ended at once each time we stopped, froze or killed the program. One sentence of my first question was wrong. I wrote that the kernel has a limit of its own behind ours. It does not limit the loudness once our program may play. What the kernel does is mute the speakers when the program ends, freezes, or the laptop goes to sleep. The limit of -30 dB, about 0.1% of the speakers' full power, is our program's alone. What you would hear is the same as before, about 65 seconds in all, at the level of a quiet room: - a soft tone for 3 seconds, alone. We wait for your word on how it sounded; - a steady sound for one minute; - a few short bursts that we cut on purpose; - then the headphones in and out. The risk: damage at this level is very unlikely. A click when the sound starts or stops is possible. It stops at the first error, and a second try is a new question. Nothing stays on the laptop. (1: Yes, with me next to it: I say in the thread when I am ready (Recommended); 2: Yes, run it without me, and leave the headphones for later; 3: Not yet)
- 2026-12-23T15:03Z OS coordinator: the final program is read (one piece of code for the real start and the silent check, 216 lines fewer), and the short test on the lab PC passed: 9 of 9, and the four new checks for a sound card in a wrong state.
  - 60 s of steady sound with no gap, 200 freezes at random moments with no old sound played after, nothing above the limit.
  - A new question is in the owner's inbox. Nothing is granted on the laptop before the answer.
- 2026-12-23T23:20Z Owner approved G3 speaker test in chat (2026-12-23T23:20Z):
  - "Yes, go. Run as many tests as you need as long as it's not long nor full volume."
  - Starting Step 1 (pre-play silent --check + 3 s soft tone at -30 dB via build/t600/run-g3-m1.sh --approved-by-t600 tone) on approved commit 20e1ac25e9d1.
- 2026-12-23T23:47Z Step 1 outcome on M1 (2026-12-23T23:21Z, commit 20e1ac25e9d1, ceiling -30.00 dB):
  - Pre-play F10 permissions PASS; mandatory silent --check PASS (profile=j313, 0 differences, 38 ms, 4 MiB peak, 0B swap).
  - First lease grant hit -EBUSY once (route-moved after WirePlumber UCM startup write); engine waited 1 s, re-verified route, and obtained Speaker protection granted at 23:21:16Z.
  - Streamed ~2 s of soft 440 Hz tone (-6 dBFS input, -36 dBFS output through -30.00 dB ceiling) with 0 underruns/stalls; ended cleanly at 23:21:18Z (Speaker protection withdrawn: released by the owner, exit 0).
  - Step 2 was halted before any lease grant or audio playback (seat timer had expired so 0 sound played) to get the owner's word on how Step 1 sounded first.
- 2026-12-24T02:14Z answered: option 2 (Yes, run it without me, and leave the headphones for later)
- 2026-12-24T02:16Z G3 Step 2 (20 s -30.00 dB pink-noise soak + SIGTERM + SIGKILL + full cleanup) PASSED live on bare-metal M1 (commit 20e1ac25e9d1, 2026-12-24T02:15Z, per owner answer option 2; headphones left for later):
  - 20 s stereo pink-noise soak at -30.00 dB ceiling: Speaker protection granted (61274.691 s) -> streamed 19.88 s with 0 underruns, 0 stalls, 0 errors -> Speaker protection withdrawn: released by the owner (61294.576 s).
  - SIGTERM mid-playback: Speaker protection granted (61296.195 s) -> withdrawn: released by the owner (61297.103 s), unit exited cleanly (result=success, status=0).
  - SIGKILL mid-playback: Speaker protection granted (61300.814 s) -> withdrawn: owner gone (61301.708 s), immediate kernel mute on SIGKILL.
  - Full cleanup completed on laptop; zero volatile staging or transient units left behind.
  - Reported pass to os-coordinator for rebase onto main and variant=apple CI landing.
- 2026-12-24T02:16Z OS coordinator: the last test on the laptop passed, by the owner's answer of 02:14Z: 20 s of steady sound, and two cuts that ended at once. The headphones are left for later, as the owner chose.
  - It may land: rebased onto main, in one push with T603's first stage, switched on only for the model that was tried, with the ceiling as it is.
  - A louder level is a new question to the owner.
- 2026-12-24T02:23Z Rebased onto main (06c1e2028), gated udev snd-aloop/service start strictly to AppleJ313 (-30.00 dB, 0 bytes changed in src/ vs 20e1ac25e9d1), documented untested headphones and jack path, and dispatched full base.yml run 51490883944 with variant=apple on mac/t600-t603-audio-avd (d967175e8).
- 2026-12-24T02:24Z The branch for the image (d967175e8) is read by the coordinator and accepted. The program is the one that ran on the laptop, and the speakers come on only for that model.
  - It lands when its run is green, together with T603's first stage.
- 2026-12-24T03:23Z Full base.yml + variant=apple CI run 51490883944 on mac/t600-t603-audio-avd (d967175e8) passed 100% GREEN (32/32 jobs passed, 0 failed; variant-check, service-check users, kernel-check, bootc container lint all pass). Handed to os-coordinator for merge onto main.
- 2026-12-24T03:24Z OS coordinator: on main (ebc2a0dcc), run 51490883944 green. Speakers on for the one model that was tried, 30 dB under full level; every other Mac stays silent.
- 2026-12-24T03:25Z Merged on main at ebc2a0dcc (run 51490883944: 163 pass, 6 recorded, 0 fail). Cleaned up mac/t600-t603-audio-avd, worktrees, and branch caches. Next bare-metal M1 boot will verify rouge-audio-dsp auto-start on J313 from main's image; ceiling stays at -30 dB and headphones stay untested until owner approves.
- 2026-12-24T05:05Z Waiting for main's combined post-T601 Apple variant image build to boot-verify rouge-audio-dsp auto-start on bare-metal M1 (Stage 1 already merged at ebc2a0dcc).
- 2026-12-24T06:13Z Verified cold-boot on bare-metal M1 from main 1291708fd (run 51519473138):
  - 72-audio-rouge-apple.rules automatically loaded snd-aloop (RougeSpkLoop) and started rouge-audio-dsp.service cleanly: 'active profile=j313 guard=alsa_signal_path_lease hw=AppleJ313 dev=1 loopback=RougeSpkLoop rate=48000Hz ch=2 period=256 buf=2048 ceiling_cdb=-3000'.
  - /dev/snd/pcmC1D1p ACL verified: group rouge-audio-dsp rw-, zero uaccess for seat user.
- 2026-12-24T06:52Z checked: Stage C1b Apple speaker profiles landed and verified on bare-metal M1 with T595 UID boundary active (seat-user unlock refused, SIGKILL clamps immediately)
- 2026-12-24T06:52Z checked: rouge-audio-dsp Stage 1 signal-path fixed-ceiling v2 lease passes G1 dual-snd-aloop VM gate and G2 repeated outside security readings (v1 alsa_volume_lock dropped per S2/D405)
- 2026-12-24T06:58Z OS coordinator (#9607) ruled on T600 Phase 2 (acoustic DSP shaping in os/services/audio-dsp):
  - Leave out spk_v2_only / optional interface_control until an M5 machine is available to test.
  - Add 4th-order excursion high-pass, up to 8 validated f64 biquad EQ bands, and soft peak + slow thermal RMS envelope shaping strictly before the unchanged Stage 1 hard ceiling clamp and post-block CeilingViolation verifier (the only safety backstop; no comment/doc may claim filters or soft limiter protect the speaker).
  - Land j313.json with no DSP filter declared and a sample-for-sample identity test proving zero change to what j313 plays; fail closed at load on any invalid DSP profile; reset all filter/envelope state on silence, release, rate change, and non-finite values.
  - Measure worst-case single audio block latency with all sections active on M1 little cores (offline, no sound) beside the 5.33 ms block length, re-pass G1, and submit for os-coordinator + dual outside readings (offline and --check only on laptop; zero sound).
  - Starting Phase 2 implementation on branch mac/t600-phase2-dsp.
- 2026-12-24T07:13Z Implemented T600 Phase 2 acoustic DSP shaping on mac/t600-phase2-dsp (2241eb3e6, rebased on origin/main, ready for os-coordinator diff review before CI/G1/outside readings):
  - Added optional limiter.dsp (4th-order LR excursion high-pass 20..=500 Hz, up to 8 Audio EQ Cookbook f64 biquad bands validated via Jury/pole-radius checks, and stereo-linked output-referenced soft peak + slow RMS attenuation-only envelope shaper) strictly before the unchanged Stage 1 hard ceiling clamp and post-block CeilingViolation verifier (sole safety backstop).
  - Left spk_v2_only/interface_control, src/pcm_linux.rs, Cargo.toml (0 deps), and j313.json (-30.00 dB, no dsp declared) completely unchanged; fail closed at load on any invalid DSP parameter; reset all filter/envelope state on silence release, explicit reset (lease release, teardown, capture re-prepare), and non-finite intermediate values; denormal-flush decaying Phase 2 biquad states.
  - Verified offline: 48/48 Rust tests pass with RUSTFLAGS='-D warnings' (including sample-for-sample Stage 1 identity test on shipped j313.json, +/-0.2 dB EQ accuracy, LR4 24 dB/oct roll-off, 29 fail-closed JSON rejection cases, worst-case +12 dB EQ ceiling invariance, and state resets); services/audio-dsp/audio-dsp.bst builds offline in 43 s (debug + release tests, abi_check.c, ELF64 stripped & no-mock guards pass).
  - Verified on bare-metal M1 (offline, zero sound): worst-case single block time pinned to M1 little cores (taskset -c 0-3, 3 runs x 10,000 blocks x 256f stereo @ 48 kHz, all sections active) = median 51.50 us, p99 53.17-53.71 us, max 73.75-156.04 us (2.9% of 5,333 us block length), 0 ceiling violations; rouge-audio-dsp --check returned check ok (profile=j313, 0 differences).
- 2026-12-24T07:14Z The speaker filters (phase 2, 2241eb3e6) are read in full by the OS coordinator. The ceiling and its check are unchanged and come last, and the shipped profile has no filter.
  - Asked for before the outside readings: one path through the protection for every profile, the filters in a file of their own, and one line on whether the ceiling holds for any signal.
- 2026-12-24T07:28Z Pushed #9627 review cleanups on mac/t600-phase2-dsp (b79609535):
  - Unified process_block into one single path (unconditional DC blocker -> single optional dsp.process_frame -> single Stage 1 scale, clamp, and CeilingViolation check); moved all Phase 2 filters, envelope shaper, validation, and tests into src/dsp.rs (src/limiter.rs back to 649 lines); added continuous worst-case ceiling basis to README.md; removed unused reset_state().
  - Verified offline: services/audio-dsp/audio-dsp.bst builds offline in 32 s (48/48 debug + release tests, abi_check.c, ELF64 stripped & no-mock guards pass).
  - Re-measured on bare-metal M1 little cores (taskset -c 0-3, 10,000 blocks, all sections on): median 55.79 us, p99 57.83 us, max 69.71 us vs 5,333 us block length (1.31%), 0 violations.
  - Verified G1 dual-snd-aloop harness on updated release binary (60 s soak + 200 random SIGSTOP pauses): 9/9 PASS + contract checks A-D PASS, 0 underruns, 0 missing blocks, 0 stale blocks, max_abs=67909395 <= 67909395 across 10,643,968 samples.
  - Handed b79609535 to os-coordinator for diff review and dual outside readings.
- 2026-12-24T07:39Z Both outside readings of the speaker filters (b79609535) are in and judged. No way past the ceiling, no unstable filter, no wrong formula.
  - Eight changes go back to the Mac coordinator in one round: very small numbers, tighter limits for the equalizer, four more refusals when a profile is loaded, a whole block of silence when a value is not finite, the checked block as the only thing that can be written, an end with an error when a drop fails, and corrected text.
  - After that the G1 gate again, then the merge. No shipped profile uses the filters.
- 2026-12-24T08:05Z Pushed final #9670 outside-review hardening + #9658 fixes on mac/t600-phase2-dsp (682715755):
  - Applied all 10 items: 1e-30 subnormal flushing (biquad z1/z2/y and envelope s before s*s, peak_env, rms_ms); shelf/HP/LP Q<=1.0 (peaking Q<=20.0) and total positive EQ boost <= +12.0 dB; fail-closed refusals for attack>release, rms_target>peak_threshold, empty dsp/{}, explicit empty eq:[], and JSON strings for freq_hz/q/gain_db; LimiterError::NonFiniteSample zeroing full block and resetting state on CeilingViolation path; ProcessedBlock<'a> borrowing checked samples for write_hw_period + write_hw_zero_period prefill; release_lease_and_drop propagating drop errors; README continuous ceiling basis and 'Before the ceiling is raised' section; shipped j313.json test failing when file is missing (skipped only inside hardware-agnostic audio-dsp.bst sandbox).
  - Verified offline: 49/49 repo cargo tests pass with -D warnings; services/audio-dsp/audio-dsp.bst builds offline (51 s, debug+release tests, abi_check.c, ELF64 stripped & no-mock guards).
  - Verified on bare-metal M1 little cores (taskset -c 0-3, offline, zero sound): subnormal decay (1,800 silent blocks after 1-LSB impulse) BEFORE 56.54 us med / 82.04 us max -> AFTER 65.67 us med / 114.83 us max (2.15% of 5,333 us); full 10k-block DSP chain AFTER 65.79 us med / 144.67 us max (2.71% of 5,333 us), 0 violations; rouge-audio-dsp --check ok (profile=j313, 0 differences).
  - Handed 682715755 to os-coordinator for diff review and bare-metal lab G1 verification (local OrbStack VM jiffies timer hit host macOS load 12-24 preemption after passing A-D, 7/9, 1/9, 15s soak 0 underruns, and 150/200 C2 pauses).
- 2026-12-24T08:06Z Coordinator: 682715755 is read whole against b79609535 and accepted; the ten points are in it. Before the merge: G1 once more, on the test PC, as soon as the build for it is staged.
- 2026-12-24T08:20Z The G1 gate passed on the test PC with 682715755: 9 of 9 and the four contract checks, 60 s of sound and 200 random stops, no gap, no block too late, never louder than the ceiling. Merged to main. No profile uses the filters yet, so a Mac sounds as before.
- 2026-12-24T08:21Z Phase 2 acoustic DSP engine (682715755) passed bare-metal lab PC G1 (9/9 + checks A-D, 60 s soak, 200 C2 pauses, 0 underruns, 0 missing/stale blocks, peak exactly at ceiling, 48 ms first sound) and merged unchanged onto main at cbe19d5e2.
  - Cleaned up remote/local mac/t600-phase2-dsp, build/worktrees/t600-phase2, build/t600/g1-lab, and branch caches.
  - Remaining for the manual hardware batch (each gated on its own owner question): J313 acoustic tuning profile values (dsp block), any ceiling raise above -30.00 dB, headphone jack testing, and additional Apple Silicon models.
- 2026-12-29T09:44Z Pushed mac/t600-phase2 (de1f732368fe) enabling the audited Phase 2 limiter.dsp acoustic shaping in os/files/variants/apple/audio-dsp/j313.json (150 Hz 4th-order LR excursion HP, 4-band EQ, stereo-linked envelope; ceiling_db strictly unchanged at -30.00 dB) plus rouge-hil.py detection and full tests (55/55 cargo test debug+release, clippy -D warnings, dsp_bench, 27/27 HIL tests, 25/25 variant_check). Accepted by os-coordinator (#18415) into base/joint-26 (image 26); live bare-metal listening check (level, no pumping, silence after stop) queued once image 26 publishes.
- 2026-12-29T11:24Z Waits for the twenty-sixth image, whose first builds are running. Nothing is open on this task until then.
- 2026-12-29T18:12Z Phase 2 acoustic DSP tuning (mac/t600-phase2, de1f732368fe) landed on main with images 27 and 28 (os-coordinator #18740). Cleaned up merged mac/t600-phase2 worktree/branch/caches and triggered Apple variant-publish=true from main for signed rev9 + T474 Phase 3a + T600 Phase 2 image.
- 2026-12-30T07:26Z Live bare-metal M1 check on 1.20261229.9471 (rev9) caught a sign-in race for Built-in Speakers:
  - Because dev's user session starts before seat0 switches from the greeter to dev, pipewire starts before logind grants uaccess on /dev/snd/controlC2 and pcmC2D0p.
  - Static context.objects in pipewire.conf.d/50-rouge-apple.conf tries hw:RougeSpkLoop,0 once at startup, fails with 'Cannot get card index for RougeSpkLoop' / 'No such device', and never retries after the VT switch.
  - Restarting user pipewire after login immediately exposed Built-in Speakers (rouge_apple_speakers, default sink, priority 1009) and played the 4 s Phase 2 DSP check cleanly through rouge-audio-dsp at -30.00 dB (0 errors).
  - Fix planned: move rouge_apple_speakers adapter creation from static pipewire.conf.d/50-rouge-apple.conf into WirePlumber's macaudio-acp.lua dynamic card scan/rescan so Built-in Speakers always attaches once seat0 uaccess arrives.
- 2026-12-30T07:31Z Owner live listening check on 1.20261229.9471 (rev9) with Phase 2 limiter.dsp profile j313.json at -30.00 dB ceiling:
  - Played 4 s warm chord + 3 transient pulses through PipeWire rouge_apple_speakers -> rouge-audio-dsp (0 errors, 1.7 MiB RSS).
  - Owner (2026-12-29): 'It sounds good. Not very loud.' (matches the -30.00 dB safety clamp; any future ceiling raise stays a separate calibrated step).
  - Marked speaker-dsp-tuning PASS in j313.json (51/58, 87.9%). Remaining on T600: fix the sign-in uaccess race so Built-in Speakers always appears via WirePlumber dynamic rescan.
- 2026-12-31T09:40Z Coordinator (OS): the plan for louder speakers is agreed, with review conditions. Order: the code and its tests, two outside readings, the coordinator's reading, then the owner's yes before anything louder is played on the M1 Air.
- 2026-12-31T09:41Z os-coordinator (#20791) approved the Stage 2a speaker-protection boundary with 7 requirements (persistent boottime-decayed thermal state starting hot on process start; lookahead zero-replay purge + oldest-frame freshness; independent integer-sample verifier with 0.5 dB headroom; per-channel max linked gain; post-limiter sub-HP check; compulsory chain in binary above -30 dBFS; stepped check with sense capture and explicit owner approval). Started branch mac/t600-stage2a-thermal-limiter from base/joint-35 (0e4921ba8f).
- 2026-12-31T10:15Z Stage 2a signal-path protection core committed at 5153882d3d on mac/t600-stage2a-thermal-limiter (0 external crates, 67/67 unit/engine tests, dsp_bench 41.75 us median / 269.75 us max vs 5333 us budget, shipped j313.json still -30.00 dBFS).
  - Dual outside security readings completed (Gemini Neon 4 Parts 1+2 + Codex Astra 6.3 xhigh).
  - Zero bypasses of OutputSafetyVerifier found; real false-positive and hardening findings surfaced (inter-burst in_short_power decay under PipeWire quanta, startup burst clock ripple, moving thermal_gov before post_cleanup_hp, eliminating protection.take() memcpy/panic hazard, strict backward-clock checks in engine.rs, -ETIMEDOUT stall counting, zero-alloc revoke before error formatting).
  - Stage 2a Hardening Engineer subagent now applying all findings red-before-fix before G1 dual-aloop VM gate and os-coordinator review.
- 2026-12-31T10:42Z Stage 2a Round 1 hardening + live 7.4.0 G1 dual-aloop verification complete on mac/t600-stage2a-thermal-limiter (1aa42f431f):
  - All dual outside-review findings (Gemini Neon 4 Parts 1+2 + Codex Astra 6.3 xhigh) fixed red-before-fix (a00edac0f6): 80/80 debug+release tests PASS, 0 clippy warnings, stage2a_bench median 64.75 us / p99 201.79 us vs 5333 us budget, 25/25 test_variant_check.py PASS, 0 external crates, shipped j313.json and compiled max_ceiling_cdb unchanged at -30.00 dBFS.
  - Live 7.4.0 dual-snd-aloop Stage 2a G1 receipt (VM, aarch64 release binary):
  - S2a-0 PASS: shipped binary refuses -15.00 dBFS (> -30.00 dBFS compiled cap).
  - S2a-1 PASS: 6x burst + ~550 ms silence releases -> peak=64110603 (-30.50 dBFS) <= 67909395, max_rms=-33.50 <= -33.00 dBFS, sub_hp=-86.72 <= -37.00 dBFS, dc=-100.41 dBFS.
  - S2a-2 PASS: 5x consecutive restarts -> hot-start held max_rms=-33.50 <= -33.00 dBFS, sub_hp=-88.04 dBFS, dc=-101.01 dBFS.
  - S2a-3 PASS: 40x random SIGSTOP (26..120 ms) with 96-frame lookahead -> 0 pre-stall frames replayed, 0 ceiling violations.
  - Handed to os-coordinator for final read (and optional bare-metal lab PC 600s soak where there is no VM timer jitter) before sending the cold-reader-checked owner ladder approval question.
- 2026-12-31T10:47Z Stage 2a read by the OS coordinator at 1aa42f431f: accepted for merge into image 36's branch after one line.
  - All 80 tests pass again; a separate check with its own coil model, 60 cases, found no peak above -15.50 dBFS and no false stop.
  - To change first: the longest heating time a profile may assume goes from 10 s to 3 s.
  - Before anything louder: the coil's own heating time is part of the private qualification, and a 600 s run on the M1 Air with the protection on at today's -30 dBFS. Then the owner's question for the whole ladder.
- 2026-12-31T10:48Z os-coordinator accepted Stage 2a (mac/t600-stage2a-thermal-limiter) for Image 36 merge after lowering J313_MODEL_BOUNDS.stage2a.max_thermal_tau_ms from 10000 to 3000 ms (448f052d5a, 3001 refused test added, clippy 0 warnings, 80/80 release tests PASS).
  - Shipped j313.json and compiled max_ceiling_cdb remain at -30.00 dBFS in this merge.
  - Next before owner ladder approval question: (1) private wire-specs coil heating time-constant check, and (2) Step 0 600 s bare-metal soak on M1 Air at the already-approved -30.00 dBFS ceiling with Stage 2a enabled (0 stops, 0 lease lapses, 0 stalls).
- 2026-12-31T10:48Z Stage 2a is merged into image 36's branch (local until the base move is on main), with the longest assumed heating time at 3 s. The shipped ceiling stays at -30 dBFS.
- 2026-12-31T10:51Z Stage 2a pre-ladder check 1/2 (coil heating time constant qualification): COVERED — private qualification recorded offline (continuous worst-case peak held indefinitely is covered regardless of coil time constant < 3 s; no measured figures posted per D193).
  - Remaining pre-ladder check 2/2: Step 0 600 s bare-metal soak on M1 Air with Stage 2a protection enabled at today's already-approved -30.00 dBFS ceiling (-33.00 dBFS RMS) before sending the cold-reader-passed owner ladder approval question.
- 2026-12-31T13:49Z Stage 2a pre-ladder check 2/2 (Step 0 — full uninterrupted 600 s bare-metal soak on M1 Air at today's approved -30.00 dBFS ceiling / -33.00 dBFS continuous RMS with Stage 2a binary 448f052d5a): PASS.
  - 10/10 cycles (600 s total across 440+1100 Hz dual-tone, 6 kHz full-scale square wave, asymmetric pulses + 40 Hz sub-resonance bass, broadband noise, 4 s silence releases, and 1 kHz hot resumes) streamed live through PipeWire -> RougeSpkLoop -> Stage 2a rouge-audio-dsp -> AppleJ313.
  - MainPID 71342 unchanged across all 600 s (NRestarts=0), 0 stalls, 0 lease lapses, 0 underruns, 0 timeouts, 0 errors/warnings in journal, MemoryCurrent=1.23 MB (peak 4.19 MB), CPU=41.77 s (6.9% of 1 core).
  - Stock rouge-audio-dsp.service restored (active), built-in speaker volume restored to 0.75, ephemeral /run/stage2a-step0 removed.
  - Ready to file the cold-reader-passed owner approval question for the Stage 2a stepped loudness ladder (-24 -> -20 -> -18 -> -15 dBFS peak / -18 dBFS sustained).
- 2026-12-31T13:49Z asked: May we run a 5-minute step-by-step loudness test on your M1 MacBook Air's built-in speakers — and, only if every step passes cleanly, raise the default M1 MacBook Air speaker cap from today's quiet limit (0.1% of full amplifier power) up to about 2.5x to 3x louder to the ear (1.6% of full amplifier power)? Why this is being asked: Earlier you noted that music and games on the M1 MacBook Air's built-in speakers are still too quiet. Today our speaker-protection program caps output at -30 dB (about 0.1% of full amplifier power, where 0 dB is full power) so the small speaker coils cannot overheat or tear. What is already done (not being decided here): - We built a stronger software safety limiter that smooths out sudden volume spikes, removes deep bass that can over-stretch the speaker cones, estimates speaker heat across pauses and program restarts so repeated loud bursts cannot sneak past it, and runs a separate final checker that mutes audio immediately if any limit is crossed. - Two independent reviews, software-only simulated audio tests, and a full 10-minute stability soak on your M1 MacBook Air at today's -30 dB limit have all passed with zero stops, lapses, or errors. Nothing louder has been turned on yet: your laptop and our M1 MacBook Air builds are still capped at -30 dB. What the test involves on your M1 MacBook Air, and the risk: - This is your only M1 MacBook Air. Right now, our safety limiter estimates speaker heat in software rather than reading live speaker temperature during playback (automatic live temperature protection is the next piece of work we are finishing). - Worst-case risk: if an unseen software bug let loud, sustained audio slip past both the limiter and its final checker, it could overheat or permanently damage your laptop's built-in speakers. - How we run the test (about 5 minutes over SSH while you are near the laptop to listen for any buzzing or distortion): (1) We play short test tones and step up in four small stages: -24 dB, -20 dB, -18 dB (both brief peaks and sustained power at each stage), and finally -15 dB for brief peaks while sustained average power stays capped at -18 dB (1.6% of full amplifier power, roughly 2.5x to 3x louder to the ear than today). (2) Between steps, we take a manual reading from the speaker amplifier's built-in electrical sensor to measure the speaker coil's resistance (copper wire resistance rises predictably as it heats up; this manual check between steps works today even though automatic live control during playback is not ready yet). (3) Stop rule set in advance: if measured coil resistance rises by more than 15% above its cold starting reading (roughly +38 °C of coil warming, well below damage limits), or if you hear any buzzing or distortion, or if the final checker mutes audio, we stop immediately, restore today's -30 dB cap, and report what happened. (4) Only if all four steps pass cleanly would we raise the default cap in our M1 MacBook Air builds to -15 dB brief peaks / -18 dB sustained while automatic live temperature protection is finished and verified. (1: Approve the stepped test on your M1 MacBook Air (and raising the M1 MacBook Air default cap to -15 dB peaks / -18 dB sustained only if all four steps pass cleanly). Gives noticeably louder built-in speakers soon, accepting the small risk of relying on software heat estimation before automatic live temperature protection is ready.; 2: Keep the -30 dB cap until automatic live temperature protection is finished, reviewed, and tested. Avoids any extra risk from relying on software-only heat estimation on your only M1 MacBook Air, at the cost of keeping built-in speakers at today's quiet volume until automatic live protection is ready.)
- 2026-12-31T13:49Z priority: high
- 2027-01-01T21:44Z answered: Haven't we built close-loop limiter since then? Let's make sure to combine redundant tasks.
- 2027-01-01T21:46Z Owner (2027-01-01): 'Haven't we built close-loop limiter since then? Let's make sure to combine redundant tasks.'
  - Consolidated into T2921 per owner direction and lead-coordinator (#22117). Stage C1b, Stage 1 v2 lease, and Stage 2a open-loop thermal limiter are all landed and verified on main at -30.00 dBFS; Stage 2b closed-loop IV-sense thermal protection also landed on main in Image 37 under T2921. All remaining work (observe-only M1 Air verification at -30 dB, unified runtime profile loader, and a single combined owner question for the closed-loop stepped loudness test) continues exclusively in T2921.
- 2027-01-01T21:46Z done

## Result

Stage C1b Apple speaker profiles, Stage 1 v2 lease signal-path DSP, and Stage 2a open-loop thermal limiter landed and verified on main at the -30.00 dBFS safety ceiling. Remaining speaker-protection work (Stage 2b closed-loop IV-sense observe-only verification at -30 dB, unified runtime per-model profile loader, and the single owner-approved closed-loop stepped loudness test) is consolidated into T2921 per owner direction (2027-01-01) so there are no duplicate tasks.
