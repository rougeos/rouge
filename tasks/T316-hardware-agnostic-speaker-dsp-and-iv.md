---
id: T316
title: Hardware-agnostic speaker DSP and IV-sense protection service (os/services/audio-dsp)
status: in-progress
owner: mac-coordinator
area: os
created: 2026-12-21
updated: 2026-12-22T04:29Z
---

## Goal

Owner: mac-coordinator.

Candidate implementation for D192 and T300 (Q178) on branch `base/audio-dsp` in worktree `build/worktrees/sound-dsp`.

Moves the zero-dependency single-process Rust speaker DSP and IV-sense thermal/excursion protection engine into `os/services/audio-dsp/`, following `os/docs/service.md` and `os/services/example/`.

Runs as dedicated system user `rouge-audio-dsp` (proposed fixed UID 851 in `os/files/services/users`, kept local to the branch until merge), group `audio`, zero capabilities by default, `ProtectSystem=strict`, `PrivateNetwork=yes`, `DevicePolicy=closed` allowing only `char-alsa rw` and `char-hidraw r`.

Opens only the matched internal speaker PCM/mixer devices, read-only `/usr/share/rouge-audio-dsp/profiles/*.json`, read-only DT/DMI model IDs, and read-only IIO/hidraw lid-angle + hwmon sensors; headphones and external outputs are left untouched.

Fail-safe on crash/exit (`panic = "abort"`): on Apple Silicon `snd-soc-macaudio`, the kernel 250 ms speaker-protection lease expires and clamps hardware speaker gain back to its safe low-power ceiling automatically; on non-Apple platforms without a kernel lease, playback falls back to unboosted plain output at safe gain.

## Done when

- [x] os/services/audio-dsp/ crate, hardened unit, sysusers.conf (proposed UID 851), BuildStream element, and allowed-paths committed on branch base/audio-dsp
- [x] 11/11 unit/integration tests, --selftest, and --benchmark (<1% CPU at 48 kHz) pass with zero warnings
- [ ] Both outside reviews (correctness + security) pass and Q178 / T302 open points are settled before landing into os/files/services/users and image stacks

## Log

- 2026-12-21T09:37Z checked: os/services/audio-dsp/ crate, hardened unit, sysusers.conf (proposed UID 851), BuildStream element, and allowed-paths committed on branch base/audio-dsp
- 2026-12-21T09:37Z checked: 11/11 unit/integration tests, --selftest, and --benchmark (<1% CPU at 48 kHz) pass with zero warnings
- 2026-12-21T09:37Z Committed os/services/audio-dsp/ (zero-dep MIT Rust crate, hardened unit, sysusers.conf with proposed UID 851, README with Threat List and fail-safe analysis), os/elements/services/audio-dsp/audio-dsp.bst, and os/files/services/audio-dsp/allowed-paths on branch base/audio-dsp.
  - Verified: RUSTFLAGS=-D warnings cargo check --all-targets --offline PASS, 11/11 release tests PASS, --selftest PASS, --benchmark 0.198%/0.243%/0.257% CPU (506x/411x/389x realtime) at 48 kHz.
- 2026-12-21T10:19Z Coordinator: the Mac work's first landing is planned in three stages on its task T324 (area mac): the kernel patches, the keeper of the machine's secret, then the rest, with Apple's sound profiles moved out of this service into hardware/apple/. Conditions given: each stage read for the rule on private notes before its first push (a pushed branch is public), the outside readings run by me at the merge, the kernel's base named and pinned
- 2026-12-22T02:16Z Stage C1a started on base/audio-dsp (rebased onto main e50f2fc4) following the OS coordinator's 7 Stage C conditions (#1222).
  - Decoupling all maker profiles out of os/services/audio-dsp/, dropping lid-angle/hidraw and future acoustic tuning (D192/Q178) so scope is strictly safe speaker protection, replacing amixer subprocesses with direct Linux ALSA ioctls, enforcing the no-kernel-guard digital-only invariant, and adding the generic VM no-profile test (part AD in accounts.py).
- 2026-12-22T02:38Z Stage C1a committed locally on base/audio-dsp (SSH-signed commit 97f2710d on origin/main e50f2fc4; 24 files, +4926/-11; unpushed) and handed to OS coordinator for pre-push reading along with decision-record facts.
  - Decoupled all Apple profiles out of os/services/audio-dsp/, removed lid_angle.rs/char-hidraw and all future acoustic tuning (D192/Q178), implemented pure-Rust Linux ALSA control + PCM capture ioctls (compile-time LP64 ABI assertions, zero external crates, 100% MIT), enforced KernelGuardMode (alsa_volume_lock vs none) structurally, and added generic VM test part AD (os/tests/audio-dsp-guest.py).
  - Verified locally in rouge-base and on live bare-metal RougeOS: cargo test --release 10/10 PASS, BuildStream services/audio-dsp/audio-dsp.bst PASS in 11 s (stripped ELF64 = 463,720 B, 4 files, zero /usr/lib/debug), service-check paths/users/test (user + root) PASS, product-absent self-test 4/4 PASS, test_harness 32/32 PASS, systemd-analyze security = 0.9 SAFE, clean no-profile exit 0 under PrivateDevices=yes.
- 2026-12-22T02:40Z Coordinator: stage C1a's unpushed commit (97f2710d, 24 files, the generic speaker-protection service under os/services/audio-dsp) read before its push. The private-notes rule: clean (no observation of anyone's hardware, no personal detail, no path; the numbers live in profiles that are not in it).
  - Not cleared yet; six changes asked for:
  - the unit gave the service every sound device, microphones included (group audio with all ALSA devices allowed): the generic unit carries no audio group, the variant grants the two nodes it needs;
  - one kernel driver's control name, keepalive word and interval were compiled into the generic service: they go into the profile;
  - the digital limiter is on no audio path (reached only from tests) and the mode with no kernel guard matches a profile and exits: both are removed, and a profile for a machine whose kernel does not hold the safe state is refused;
  - what happens when nothing plays, and a bound on restarts;
  - a plain statement of what has run on real hardware;
  - the test part placed by T320's table after a rebase.
  - Accepted: user number 851, zero capabilities, closed device policy, TEST image only
- 2026-12-22T02:57Z Applied all 6 pre-push review items (#1241) on base/audio-dsp (SSH-signed commit 8d9a248b on e50f2fc4; 23 files, +5322/-11; unpushed) and returned to OS coordinator for second pre-push reading.
  - Dropped SupplementaryGroups=audio; moved all kernel-driver ABI fields (unlock_control, activity_control, unlock_magic, ping/lease/poll timings) into the profile kernel_guard block; deleted unreachable limiter.rs, audio pipeline, and none guard mode; implemented real ALSA control-event IDLE <-> ACTIVE state machine with passive cooling and StartLimitIntervalSec=60/StartLimitBurst=5; updated AD1/AD2 tests and README.
  - Verified in rouge-base (10/10 release tests, BuildStream 529,256 B stripped ELF64, service-check paths/users/test user+root, product-absent, test_harness) and live on bare-metal Apple Silicon hardware (0.9 SAFE, idle/active unlock/sense-PCM open/post-stop kernel lock timeout/SIGTERM exit 0).
- 2026-12-22T02:57Z Coordinator: the amended commit (8d9a248b) read and cleared for its first push to base/audio-dsp. The six points are met: no audio group in the unit; the driver's control name, keepalive word and timings come from the profile; the limiter and the mode with no kernel guard are gone (a profile without a kernel guard is refused); the service waits in an idle state when nothing plays, with a start limit in the unit; the guarded path has run against the real driver on the laptop (idle, a short playback, stop, SIGTERM), steady playback being the next stage's first condition. Private-notes rule: clean. Asked before the merge: made-up control names in the tests' synthetic profiles, a merge of main once T320 is there, the test part placed by its table
- 2026-12-22T02:59Z OS coordinator cleared 8d9a248b for first push (#1245). Pushed base/audio-dsp with 8d9a248b + f19480fb (synthetic test control names + branch CI trigger [accounts] [lint]); selective CI run 50958940734 in progress.
- 2026-12-22T02:59Z Coordinator: base/audio-dsp is pushed (8d9a248b as cleared, then f19480fb: made-up control names in the three synthetic test profiles, and the branch's trigger line); f19480fb read after its push: names and the trigger line only. The Mac coordinator named the parts of the device layer it trusts least, for the outside readings at the merge: the hand-written kernel structures (checked at compile time, run live on aarch64 only), suspend while active and an unbounded drain of control events, and an ignored error before a gain write
- 2026-12-22T03:57Z Selective CI run 50958940734 on base/audio-dsp (f19480fb) passed 100% green (53.2 min).
  - AD1 PASS: UID/GID 851 nologin, SupplementaryGroups empty, StartLimitBurst=5, systemd-analyze security 0.9 SAFE, clean no-profile exit 0 under PrivateDevices=yes + DevicePolicy=closed, zero restarts.
  - AD2 PASS: DMI matched synthetic alsa_volume_lock profile (--check-profile rc=0; missing card rc=1) and all 5 negative controls refused.
  - AD3 PASS: stripped ELF64 541,584 B (x86_64) / 529,256 B (aarch64), 0755 root:root, zero maker profiles on generic image; AD-time = 39 s (one boot).
  - Merged origin/main (ba06893d, T320 CI splits) into base/audio-dsp as SSH-signed commit d4017bf5, placing AD (39 s) in short-2 and full-mode O, and pushed for the full unmarked merge-proof CI run 50967579362.
- 2026-12-22T04:09Z OS coordinator: both outside readings of stage C1a (d4017bf5) are back; it does not merge yet.
  - Sound, by both readers against the kernel's headers: every structure and all fourteen ioctl numbers on both architectures, the constants, the signal handling, the exit with no profile before any device is opened.
  - Blocking, all in the code: a non-finite model state opens the gain for good; the lease is renewed before the first sense frame; a restart forgets the heat; cooling is credited without knowing there is silence; the gain written can be louder than asked; a failed gain write does not stop renewals; stall detection can be postponed for ever; an overrun or a suspend is an exit and uses the start limit; a stop can be followed by a renewal; card and control matched loosely.
  - For the first profile on real speakers (C1b): what proves that sensing is alive, the excursion law, open and short circuits.
  - Asked of the Mac coordinator before a third round: whether a smaller first form exists, where a profile carries a fixed ceiling that is safe by the maker's numbers and the model can only attenuate below it
- 2026-12-22T04:11Z OS coordinator: the Mac coordinator answers that a fixed ceiling safe for continuous full-scale signal exists for these speakers, well above the kernel's level and below full level. The round takes that form: each profile carries a required ceiling, the model can only attenuate below it, enforced at the one place every gain write goes through; the first profile ships at the continuous-safe value and raising it is a later change with its own measurement. The ten blocking findings are fixed in the same commit, checks first, read by the OS coordinator before its push
- 2026-12-22T04:27Z Committed Stage C1a outside-review fixes locally on base/audio-dsp (SSH-signed commit b7693dee, 9 files, +2586/-610, unpushed) and handed to OS coordinator for pre-push reading.
  - Test-first: 10 failing tests written first reproducing all mockable findings (0-7, 9-10) before production edits, then fixed to 28/28 unit + integration tests passing (debug and release, zero warnings).
  - Requires max_gain_db (continuous-safe ceiling, no default) enforced in one gain-write point (resolve_gain_write_raw) with garbage-input test (+5, 0, NaN, +/-inf, stale cache), replaces Forward Euler with single-step Backward Euler, enforces conservative hot-start clamp, separates IdleConfirmed/CaptureValid/Unknown, writes safe gain before first unlock after valid sense frames, collects all control errors across full slot counts, bounds drain_events with absolute stall deadline and non-blocking PCM, recovers EPIPE/ESTRPIPE in-service preserving thermal state, and tightens unit hardening (0.8 SAFE).
  - Verified in rouge-base (BuildStream aarch64 529,256 B stripped ELF64, service-check paths/test user+root, product-absent, test_harness 40/40) and live on bare-metal Apple Silicon hardware with steady PipeWire playback (capped at continuous-safe max_gain_db raw 179/201 across 16/16 samples, clamped back to safe_gain_db 161/201 on suspend, SIGTERM exit 0).
- 2026-12-22T04:29Z Coordinator: the fix commit for stage C1a (b7693dee, local, 9 files, +2586/-610) is read before its push and cleared.
  - the ceiling: max_gain_db is required with no default, and enforced at the one place a gain is written (a non-finite target becomes the safe gain; a result never above the ceiling's raw value);
  - order: safe gain written while locked, capture started, first unlock only after fresh frames, then gain before each renewal, and no renewal after a failed write or a stop;
  - an overrun, a suspend or a silence that is not confirmed idle: clamped, no renewal, no cooling credited;
  - nothing of the private notes in the diff or its message (D193); the test profiles' values are synthetic.
  - Three small points go in one commit on top, none a hazard while the ceiling is continuous-safe: the start state is the warning temperature and must not be called an upper bound; retry or exit must not hang on an error message's text; the clamped retry logs at a change of state, not every 250 ms.
  - Next: one push naming [accounts] after the run on d4017bf5 ends, then a second reading by both outside harnesses, then one full run. What a restart may assume is added to C1b's conditions
