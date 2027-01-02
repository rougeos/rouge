---
id: T2921
title: Audio DSP Stage 2b: closed-loop IV-sense thermal protection and upstream per-model speaker profiles
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-31
updated: 2027-01-01T21:46Z
parent: T600
---

## Goal

Implement full closed-loop IV-sense thermal speaker protection in rouge-audio-dsp (Stage 2b) and support reusing MIT-licensed upstream per-model thermal/DSP speaker configs so Rouge achieves full, safe macOS-like loudness across Apple Silicon Macs — including models not physically on hand for manual calibration.

Owner, 2026-12-31:

Aren't there already calibration values out there for macbook air m1 speakers as part of asahi that we can reuse? We won't always have all hardware on hand to calibrate.
Let's actually implement the whole thing in our system then. Let's do the closed loop part.

Scope:
- Keep Stage 2a (mac/t600-stage2a-thermal-limiter: lookahead peak limiter, excursion HP, persistent open-loop RMS governor, fail-closed verifier) moving as the fast foundation so the M1 Air gets an immediate safe loudness bump first (Bricks First).
- Build Stage 2b on top of Stage 2a: real-time closed-loop IV-sense capture (e.g. pcmC1D2c) tracking live per-channel voice-coil resistance/temperature and throttling dynamically, failing closed (immediate revoke + drop) on sense stall, sample desync, invalid impedance, or thermal ceiling breach.
- Support loading MIT-licensed upstream per-model thermal and acoustic DSP profiles (with proper MIT NOTICE per D477) so every supported Apple Silicon chassis gets calibrated full-range protection without manual per-model lab calibration. Keep any private hardware observations/measurements strictly in wire-specs (D193).
- Require full G1 synthetic-IV-sense VM harness tests, dual outside security reviews (Codex + AGY), os-coordinator review, and explicit owner sign-off before enabling full-headroom ceilings on bare metal.

## Done when

- [x] Design closed-loop IV-sense thermal model, fail-closed sense-fault invariants, and MIT-licensed upstream per-model profile ingestion (with NOTICE) and get os-coordinator review.
- [x] Implement Stage 2b closed-loop IV-sense protection in os/services/audio-dsp with synthetic IV-sense G1 soak & fault-injection tests (sense stall, bad impedance, thermal runaway, sudden loud bursts, restarts).
- [ ] Pass dual outside security reviews (Codex + AGY) and os-coordinator final review, then verify stepped bare-metal loudness on M1 Air with owner approval and land on main.

## Log

- 2026-12-31T10:01Z Owner confirmed (2026-12-31): plan to both reuse MIT-licensed upstream per-model speaker profiles (with NOTICE per D477) AND build/tune our own profiles where needed (e.g., for models we have on hand or want custom tuning on).
- 2026-12-31T10:01Z Owner confirmation relayed by lead-coordinator (#20831): design rouge-audio-dsp Stage 2b to support both reusing MIT-licensed upstream per-model thermal/DSP speaker profiles (with proper MIT NOTICE per D477) and shipping/tuning Rouge-native profiles where custom tuning or physical hardware is available.
- 2026-12-31T10:49Z Sent early Stage 2b design boundary to os-coordinator and lead-coordinator (#20909):
  - Single-loop non-blocking pcmC<H>D2c IV-sense capture layered on top of Stage 2a (zero extra threads, 0 external crates, 0 hot-path allocs).
  - Fail-hot dual thermal observer (persistent hot-start CLOCK_BOOTTIME two-stage T_model + live impedance T_meas from cov(V,I)/var(I), stereo-linked per-channel MAX).
  - Five fail-closed sense-fault invariants (stall, desync, stuck/zero/saturated/negative-power sense, out-of-range impedance, hard thermal limit breach).
  - Dual profile support via single strict JSON schema + compiled KnownModelBounds: pinned strictly MIT-licensed upstream per-model releases (asahi-audio <= 4.2 / MIT-era speakersafetyd tags) with dedicated NOTICE (D477), alongside Rouge-native tuned profiles.
  - Waiting on os-coordinator boundary review before opening the Stage 2b work branch.
- 2026-12-31T10:50Z Design read by the OS coordinator: may start, with nine changes sent to the Mac coordinator.
  - The main ones: stage 2a's levels are the floor whenever the measurement is missing; the verifier computes its own temperature; the measurement is compared with what was played; sense data is treated as private, since a speaker can act as a microphone; all ceilings stay unchanged when it lands.
- 2026-12-31T10:50Z os-coordinator approved Stage 2b design boundary (#20910) with 9 mandatory requirements (plus lead #20909 cold-ambient R_min margin):
  - 1. Stage 2a is the floor; Stage 2b only adds headroom while valid sense data is actively arriving (otherwise returns to Stage 2a levels, never open-loop model alone).
  - 2. Independent verifier computes its own temperature from raw sense words and written playback samples (never reads governor T_eff), alongside compiled digital peak and RMS caps.
  - 3. 7th fault class: sense voltage must match written playback samples + fixed gain (aligned for buffer delay) within tolerance, catching scale/attenuation faults.
  - 4. Strict T_eff = max(T_model, T_meas) with warm closed-machine worst-case start; prove resistance-estimate errors bias hot or add explicit margin; R_min covers cold-ambient speakers.
  - 5. Temperature does not cover excursion (peak cap stays at -15 dBFS without separate excursion qualification); branch lands with shipped ceilings unchanged.
  - 6. Two fault classes: transient sense faults (stall/desync/overrun) fall back to Stage 2a floor (latched after 3 in 10 min until restart); electrical faults (bad resistance/rail/polarity/scale) latch silent across Restart=on-failure via a service-only /run state file until next boot.
  - 7. Privacy (speaker-as-microphone): read sense only while lease held and audio playing, never log/dump raw sense samples, enforce and test seat-user + Flatpak refusal on sense device, include in both outside review prompts.
  - 8. Licensing (D477): verify actual LICENSE + per-file headers at pinned MIT commit for every converted file, record commit + SHA-256 in NOTICE, commit converted JSON (no build-time fetch), keep untested models disabled.
  - 9. D193 hygiene: keep hardware slot/rate/scale observations out of public docs/tasks/comments; code cites only public driver or pinned MIT upstream sources.
  - Order: Stage 2a pre-ladder (private coil tau check + Step 0 600 s -30 dB soak on M1 Air + owner ladder question) first, then Stage 2b implementation.
- 2026-12-31T12:19Z Owner, 2026-12-31:
  - ALso, let's use the online profiles for now, and we'll compare our own later.
  - Updated Stage 2b execution plan: target pinned MIT-licensed upstream per-model profiles first (verifying LICENSE + per-file headers at the pinned commit, recording commit + per-file SHA-256 in NOTICE per D477 and os-coordinator #20910, committing converted JSON with zero build-time fetches), while keeping the schema ready for Rouge-native profiles to compare later.
- 2026-12-31T12:21Z The profile for the M1 Air comes from the last version of upstream that is under the MIT license (2.0.2). The coordinator checked license, tag and file sums in the source itself. Later versions are under the GPL, and nothing of them is used.
  - Work on the second stage may begin. The volume limit stays as it is.
- 2026-12-31T12:22Z started
- 2026-12-31T12:22Z os-coordinator cleared MIT provenance (#21023) for AsahiLinux/speakersafetyd tag 2.0.2 (8c519e9594b6635d8a5e134d36dcb8ab5ea4a00f, conf/apple/j313.conf sha256 cb778800...) and approved opening branch mac/t2921-stage2b-iv-sense on top of Stage 2a (448f052d5a). Strict rule enforced: no line of speakersafetyd 3.0.0 or later (code or data) is read; NOTICE records original SHA-256 + 'converted by us' alongside repeatable converter script.
- 2026-12-31T12:50Z Stage 2b closed-loop IV-sense speaker protection committed at 3eb01b2e92 on mac/t2921-stage2b-iv-sense (zero external crates, shipped j313.json and compiled max_ceiling_cdb unchanged at -30.00 dBFS):
  - 92/92 debug+release tests PASS, 0 clippy warnings, abi_check PASS, 25/25 test_variant_check.py PASS, stage2b_bench median 57.96 us / p99 94.62 us / max 275.00 us vs 5333 us budget.
  - Repeatable MIT 2.0.2 converter (tools/convert_mit_profile.py) + os/files/variants/apple/audio-dsp/NOTICE (verbatim MIT license, tag 2.0.2 commit 8c519e9594, original SHA-256 cb778800, 'converted by us') + allowed-paths entry verified clean.
  - Dual outside security & speaker-as-microphone privacy readings (Codex Astra 6.3 xhigh Parts 1-2 + Gemini Neon 4 high Parts 1-4) now running.
- 2026-12-31T12:57Z Dual outside security & speaker-as-microphone privacy readings completed (Gemini Neon 4 high Parts 1-4 + Codex Astra 6.3 xhigh Parts 1-2; scratch cleaned).
  - Key findings now being fixed red-before-fix by Stage 2b Hardening Engineer:
  - C1 (Critical): terminal exit code 78 + RestartPreventExitStatus=78 + in-process muted park if electrical-fault latch persistence fails (never re-energizing a shorted coil across Restart=on-failure).
  - Open-circuit (I ~ 0) & dead-short (V == 0) impedance fault detection, level-adaptive negative-power polarity check working at both -30 and -15 dBFS, and bounded impedance fault window.
  - Per-speaker sense validity & freshness (never one speaker authorizing both), draining sense before playback submission, wall-clock stall/freshness checks, and tighter delay-aligned PlaybackRmsRing including prefill zeros.
  - Speaker-as-microphone privacy: prctl(PR_SET_DUMPABLE, 0), volatile RAII ZeroizeI16Buf, immediate sense drop on block.is_silent(), sense start_threshold=boundary + backend lease_held gate, default-deny snd-soc-macaudio udev PCM rule, and snd_aloop driver check.
  - Pinning all J313 Stage 2b per-speaker & global constants in Stage2bModelBounds (verified TI TAS2770 16.0 dBV = 8.92 V_peak), preserving OutputSafetyVerifier thermal history on fallback, zero-alloc first-grant readback, single-read SHA-256 + --base-profile validation in convert_mit_profile.py.
- 2026-12-31T13:23Z Stage 2b Round 1 hardening + live 7.4.0 VM G1/udev/systemd verification complete on mac/t2921-stage2b-iv-sense (fab6122689, on top of Stage 2a 448f052d5a):
  - All dual outside security & privacy review findings (Gemini Neon 4 Parts 1-4 + Codex Astra 6.3 xhigh Parts 1-2) fixed with 9/9 red-before-fix proofs: 105/105 debug+release tests PASS, 0 clippy warnings, abi_check PASS, 25/25 test_variant_check.py PASS, stage2b_bench median 31.21 us / p99 41.67 us / max 134.29 us vs 5333 us budget, 0 external crates, shipped j313.json & compiled max_ceiling_cdb unchanged at -30.00 dBFS.
  - Live 7.4.0 aarch64 VM receipts:
  - systemd-analyze security rouge-audio-dsp.service: 0.5 SAFE (RuntimeDirectoryPreserve=yes, RestartPreventExitStatus=78).
  - Live udev two-step ENV{ROUGE_ALOOP_PLATFORM}=="1" verified on RougeSpkLoop (pcmC0D1c/D0c/D1p stripped of uaccess, controlC0 triggers rouge-audio-dsp.service).
  - Stage 2a + Stage 2b G1 suites ALL PASS (S2a-0/1/2/3 + S2b-1 persistent electrical-fault.latch keeping lease=0 & speakers silent + S2b-2 0660 root:rouge-audio-dsp EACCES to seat user; 0 ceiling violations).
  - Handed to os-coordinator for final read (for post-Image-36 landing).
- 2026-12-31T13:23Z The Mac coordinator reports it ready on its branch (fab6122689). The OS coordinator reads it now. It lands after image 36, and the loudness limit stays where it is.
- 2026-12-31T13:26Z Read by the OS coordinator (fab6122689). The protection is right: the approved safe level stays the floor, the second check is independent, and the shipped loudness does not change. All its tests pass here too.
  - Two repairs before it lands. An ordinary sound at some pitches can look like a fault to the checks, and the speakers would then stay silent until the computer starts again. That was shown with a simulated speaker, not on the real one.
  - Before the feature is turned on for a model, a run on the real Air only observes and must report no false fault.
- 2026-12-31T13:54Z Applied all os-coordinator Stage 2b review fixes (#21075/#21076) and outside-diff-reading polish in ONE commit on mac/t2921-stage2b-iv-sense: 4f0594fe69 (on top of fab6122689).
  - Band-limited V and I identically (400-2500 Hz 2nd-order Butterworth HPF+LPF) for resistance/open/short/polarity checks while keeping broadband V/I for rail saturation, electrical heating power, and voltage prediction.
  - Separated cold-coil tonal resistive humps (Class A Stage 2b withdrawal with hysteresis) from sustained high-power physical overheating (leaky active-duration accumulator escalating to Class B latch at >= 2*tau_coil, plus physical thermal model over-limit), with explicit non-finite checks before f64::max and t_hysteresis_c < t_headroom_c validation.
  - Routed SenseReadError::Io through the Class A transient fault handler instead of fatal ServiceError.
  - Repaired tests/integration_tests.rs to assert the two-step platform snd_aloop ENV{ROUGE_ALOOP_PLATFORM}=="1" udev rule ordering and matching.
  - Verified: outside sanitized diff reading (Gemini Neon 4 high, 0 leaks, all 5 polish items applied); cargo clippy --all-targets -- -D warnings = 0; debug & release cargo test --locked = 109/109 (53 lib + 36 engine_tests + 7 integration_tests + 13 limiter_tests, 4 dsp_bench ignored -> 4/4 run with --ignored, stage2b_bench median 32.08 us); os-coordinator's coord_impedance + 56-case coord_gap PASS at both -15 dBFS and -30 dBFS; python3 -I os/tests/test_variant_check.py 25/25 OK. Shipped j313.json and compiled max_ceiling_cdb remain -30.00 dBFS.
- 2026-12-31T13:54Z Repaired and accepted by the OS coordinator (4f0594fe69). An ordinary sound is no longer taken for a fault, and a coil that is really too hot still switches the speakers off. All tests pass here too.
  - It goes into image 37 and turns nothing on: the loudness stays as it is. Before it is used on a model, a run on the real Air only observes.
- 2026-12-31T13:55Z os-coordinator READ and ACCEPTED mac/t2921-stage2b-iv-sense at 4f0594fe69 (#21089).
  - Verified by os-coordinator: 10 coil cases + 56 gap cases pass at both levels, and all 102 macOS-runnable tests pass in release (including the repaired udev test).
  - Branch mac/t2921-stage2b-iv-sense is now FROZEN at 4f0594fe69 (zero further pushes) for os-coordinator to merge into Image 37 after Image 36 lands (merges cleanly; j313.json keeps no thermal_sense and -30.00 dBFS ceiling).
  - Recorded pre-enablement / future cap-raise gates before any profile turns Stage 2b on or raises the cap above -15 dBFS: (1) observe-only run on M1 Air at approved -30 dBFS (100 Hz-20 kHz sweep, speech, music, gaps; lower min_sense_current_a gate; scalars only, zero samples logged; 0 would-be faults; impedance-vs-frequency strictly to private wire-specs); (2) tighten voltage tolerance (0.65..1.5); (3) heat 2b model from written samples during un-sensed playback; (4) re-check the 0.54 W sustained-heating threshold margin.
- 2026-12-31T13:58Z os-coordinator merged T2921 locally into base/joint-37 (#21094) and repaired two os/tools/check-sources items in the merge:
  - Restored ReadOnlyPaths=/run alongside RuntimeDirectory=rouge-audio-dsp in units/rouge-audio-dsp.service (verified with systemd: own runtime folder stays writable for the latch while the rest of /run stays read-only).
  - Registered os/files/variants/apple/audio-dsp/NOTICE in settings-notices.toml (keeper mac).
  - Note for future Mac branches: always run python3 -I os/tools/check-sources before handing off to os-coordinator.
- 2026-12-31T22:49Z Image 37's first full run stopped on both processors while building the speaker protection: a test inside it still refused the read-only run folder that the unit has again since today. The test now asks for it; all of the service's tests pass, and 37 runs again.
- 2027-01-01T02:30Z On main with image 37 (02c7e56a1a).
- 2027-01-01T02:30Z Landed on main in Image 37 (02c7e56a1a, os-coordinator #21348; j313.json keeps no thermal_sense and -30.00 dBFS ceiling). Remaining work before enabling Stage 2b on a profile: observe-only Air run at approved -30 dBFS (100 Hz-20 kHz sweep, speech, music, gaps; scalars only, zero samples logged; 0 would-be faults; impedance-vs-frequency strictly to private wire-specs), plus tighter voltage tolerance, un-sensed playback heating, and 0.54 W threshold review before any peak > -15 dBFS.
- 2027-01-01T20:09Z Owner (2027-01-01): 'Yeah reading at runtime sounds fine.' For newer Apple Silicon models whose upstream speakersafetyd (3.0.0+) / asahi-audio (>4.2) profiles are GPL-2.0-only, we may ship those upstream profile files as standalone GPL-2.0-only data files in their own separate directory/element with their own LICENSE + NOTICE (per D477) and read them at runtime as config data, without compiling or mixing GPL-2.0 data into our GPL-3.0-only rouge-audio-dsp binary. (M1/M2 models already covered by MIT 2.0.2 / 4.2 remain clean MIT conversions.)
- 2027-01-01T20:10Z Owner direction (2027-01-01, via lead-coordinator #22017): 'Yeah reading at runtime sounds fine.'
  - M1/M2 models in MIT speakersafetyd 2.0.2 / asahi-audio 4.2 remain clean MIT conversions.
  - Newer MacBooks whose upstream profiles are GPL-2.0-only may ship as standalone GPL-2.0-only data files in their own separate directory/element with their own LICENSE + NOTICE (never compiled into or mixed with GPL-3.0-only rouge-audio-dsp Rust code) and be read at runtime.
- 2027-01-01T20:10Z Owner (2027-01-01): 'Could be the only path actually, so that they all work the same.' Prefer one unified runtime-loaded standalone upstream profile path across all MacBook models (rather than maintaining two separate pipelines for MIT-converted vs GPL-2.0 runtime profiles), keeping upstream profile files in their own separate directory/element with their LICENSE + NOTICE and keeping rouge-audio-dsp enforcing generic safety invariants at load/runtime.
- 2027-01-01T20:10Z The owner agrees that profile files of newer versions of the speaker protection, under GPL-2.0-only, are shipped as separate data files and read at runtime (2027-01-01: "Yeah reading at runtime sounds fine."). They get their own element, licence and notice; our program stays our own code. The run that only observes, at -30 dB, comes on the M1 Air after the tests of the new kernel.
- 2027-01-01T20:10Z Owner follow-up (2027-01-01, via lead-coordinator #22020): 'Could be the only path actually, so that they all work the same.'
  - Use ONE unified runtime-loaded standalone profile path across all MacBook models (upstream profile data files only in their own separate element/folder with LICENSE + NOTICE + settings-notices.toml, keeping Rouge-native tuning overrides in the same runtime format).
  - Security/clean-room boundary (os-coordinator #22019): speakersafetyd 3.0.0+ code stays unread by whoever writes rouge-audio-dsp; treat profile files as untrusted input with strict numeric bounds that fail closed to the safe level (-30 dB) on any violation.
- 2027-01-01T20:10Z The owner wants one way for all MacBooks (2027-01-01: "Could be the only path actually, so that they all work the same."): the published profile files are read at runtime on every model, the M1 and M2 included.
- 2027-01-01T20:11Z Clarification (owner, 2027-01-01): 'What I meant by one path is that they could be separate files read at runtime, they don't have to all come from the same source. Some of these files can be ours.' One unified runtime profile loader/format reading separate per-model data files from disk, where each model's file may come from upstream (in its own licensed data directory/element) OR be Rouge-authored (our own profile directory/override), so both work identically through the exact same runtime path.
- 2027-01-01T20:11Z Owner clarification (2027-01-01, via lead-coordinator #22025): 'What I meant by one path is that they could be separate files read at runtime, they don't have to all come from the same source. Some of these files can be ours.'
  - Unified runtime file loader/format reading separate per-model files from disk: Rouge-authored profiles dir takes precedence when present, falling back to upstream data dir (with its own LICENSE + NOTICE); both go through the exact same runtime loader and untrusted-input bounds validation.
- 2027-01-01T21:46Z checked: Design closed-loop IV-sense thermal model, fail-closed sense-fault invariants, and MIT-licensed upstream per-model profile ingestion (with NOTICE) and get os-coordinator review.
- 2027-01-01T21:46Z checked: Implement Stage 2b closed-loop IV-sense protection in os/services/audio-dsp with synthetic IV-sense G1 soak & fault-injection tests (sense stall, bad impedance, thermal runaway, sudden loud bursts, restarts).
- 2027-01-01T21:46Z Consolidated T600 into T2921 per owner direction (2027-01-01: 'Haven't we built close-loop limiter since then? Let's make sure to combine redundant tasks.') and lead-coordinator (#22117). T2921 is now the single live speaker-protection task. Speakers stay capped at -30.00 dBFS until Stage 2b observe-only verification passes on the M1 Air (scheduled after rev11 ANE + T2078 verification), followed by one clean closed-loop stepped loudness approval question.
