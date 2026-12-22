---
id: T316
title: Hardware-agnostic speaker DSP and IV-sense protection service (os/services/audio-dsp)
status: in-progress
owner: mac-coordinator
area: os
created: 2026-12-21
updated: 2026-12-22T19:04Z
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
- 2026-12-22T04:32Z Coordinator: the small commit on top (f45e8b8f: a typed capture error with two tests, the retry logged at a change of state, the start state named for what it is) is read before its push and cleared. Both go up together once the run on d4017bf5 has ended
- 2026-12-22T04:40Z Full unmarked CI run 50967579362 on base/audio-dsp (d4017bf5) passed 100% green in 41.9 min (image x86_64 16.3 min, image products 20.6 min, image aarch64 17.8 min, lint x86_64 11.8 min, lint aarch64 9.2 min, accounts short-2 with AD 21.2 min — shortest of the 4 accounts jobs — plus all integrity, integrity-product, updates, and verdict jobs green).
  - OS coordinator cleared b7693dee and follow-up polish commit f45e8b8f (typed CaptureOpenError, state-change retry logging, start-state wording; 30/30 tests green; [accounts] in head message) for push (#1414, #1416).
  - Pushed b7693dee + f45e8b8f to base/audio-dsp; selective [accounts] CI run 50973943305 is in progress alongside the second outside reading on f45e8b8f.
- 2026-12-22T04:41Z Coordinator: the full run on d4017bf5 passed (50967579362, 41.9 min, every job). b7693dee and f45e8b8f are on the branch; their run naming [accounts] is 50973943305.
  - The second outside reading is started on f45e8b8f, both harnesses, each from an empty folder outside the repository with only the prompt (the nine source files, the unit; the project's name replaced; input closed). The first lines of the first harness's output show that folder as its working folder, a read-only sandbox and no instructions file loaded.
  - Asked of both: each of the first reading's eleven findings as fixed or not, by the code path; new faults from the fixes (above all a gain above the ceiling, a renewal without fresh measurements, an exit that leaves the controls unlocked); the kernel structures by hand; the unit
- 2026-12-22T04:50Z Coordinator: the second outside reading of f45e8b8f is back, and both harnesses end on BLOCK again (their texts and the ruling are in the untracked build/audio-dsp-review/round2/; the second harness's input was cut near the end of the profiles file).
  - Both now call right: the kernel structures and ioctl numbers on both architectures, the non-finite latch, the stable thermal step, the bounded drain and the absolute deadline, exact matching.
  - The ruling: no third round on this form. What still blocks is mostly about trusting the model and the sense data, which matters only above a continuous-safe ceiling; the first profile's ceiling is continuous-safe, and under it the model changes no gain in most of its range.
  - stage C1a is cut down to the lease and the ceiling, the model out of the gain path;
  - eight invariants are left to prove, each a finding of one or both readings (the raw value at or below the ceiling in real dB, ranges per lock state and no write cache, clamp and revoke first at start, the first unlock as a transaction, stop and failure end safe, lease timing, no silence after a transient fault, the unit);
  - everything about sensing and the model is the list of conditions for a later stage that raises a ceiling.
  - Three questions are with the Mac coordinator before any more code: whether the lease needs the sense capture, whether the continuous-safe ceiling is safe with no sensing at all, and what raising the cap in our kernel fork would take, with no service for the first usable speakers
- 2026-12-22T04:53Z Coordinator: stage C1a's service is parked, by agreement with the Mac coordinator, whose answers were: the kernel's lease needs only the renewal write, not the sense capture; a ceiling chosen for both continuous heat and worst-case excursion is safe with no sensing at all; and the cap can be set in our kernel fork for each supported model in a few lines, with no service for the first usable speakers.
  - Chosen: the kernel's cap. It avoids a privileged service on every image, a fixed UID, an extra CI part and a third review round, to hold what is a constant; the kernel enforces it across starts, crashes and suspends. It costs a small patch carried in the fork, for this maker only.
  - Conditions given: the owner's word before the kernel commit is pushed (it departs from the upstream driver's safety design, on real hardware); only a model whose value is derived and checked gets it, the others stay muted by default; the commit read by the OS coordinator before its push; a decision record in the Mac range.
  - base/audio-dsp is kept, unmerged, for the later stage; no more runs on it.
  - The later stage (sensing and signal processing above a continuous-safe ceiling, D192) must meet these before any profile raises a ceiling, from the two readings:
  - sense data proven fresh and valid: the age of samples, no backlog, nothing from before a suspend, a dead or misrouted sensor told from silence, an impedance fault stops the renewal;
  - what a restart assumes: state kept across a restart of the service, an upper bound when there is none;
  - idle proven uninterrupted before cooling is credited, and only exactly zero is idle;
  - the model's attenuations relative to the applied gain, a hard excursion limit, no step up when a clamp clears;
  - a rate fallback must not change the calibrated model;
  - the raw value proven at or below the ceiling in real dB from the control's own dB information, integer arithmetic, ranges re-read at every lock transition, no write cache;
  - clamp and revoke first at start; the first unlock as a transaction; stop and failure end safe; lease timing validated; a transient fault never silences the machine
- 2026-12-22T05:18Z Selective [accounts] CI run 50973943305 on parked base/audio-dsp (f45e8b8f) finished 100% green in 37.6 min (image x86_64 11.8 min, accounts short-2 with AD 21.9 min, verdict green). Branch remains parked per OS coordinator ruling (#1464) pending T434 and future full-headroom IV-sense stage.
- 2026-12-22T17:16Z OS coordinator: unparked by the owner's answer on T434 ('Yes let's keep muted. We've already started building the rouge dsp, why do we have to wait?'). Agreed with the Mac coordinator: stage C1a as ruled (the lease and the continuous-safe ceiling, the model out of the gain path, I1 to I8 each with its check first), then C1b (profiles at continuous-safe ceilings). Service user rouge-audio-dsp, number 853. The branch takes main by a merge after the variant's merge lands, no rebase. Kept small enough for both outside harnesses to read whole; each commit read by this coordinator before its push; the outside readings at the merge
- 2026-12-22T17:50Z Unparked per owner T434 answer and os-coordinator alignment (#2558, #2559).
  - Merged origin/main (22ec87f5, after base/variant-apple landed) into base/audio-dsp as SSH-signed commit 6812b8da, moving rouge-audio-dsp to UID 853 across os/files/services/users, sysusers.conf, unit, README, and AD guest tests (test_harness 40/40, service-check-test 110/110).
  - Delegated Stage C1a cutdown strictly to lease + continuous-safe ceiling (model, PCM sense capture, and GuardController removed; ALSA TLV integer cdB verification; invariants I1-I8 test-first; < 90 KB source budget).
- 2026-12-22T18:27Z Committed Stage C1a lease-and-ceiling cutdown locally on base/audio-dsp as SSH-signed commit 8a351e8a on top of merge 6812b8da (unpushed; 14 files, +2565/-5837).
  - Cut strictly to kernel lease + continuous-safe ceiling (safety.rs, PCM sense capture, and GuardController removed; zero floats in src/; zero external crates).
  - Total production source + unit + sysusers size: 89,285 bytes (87.2 KiB, well under 115 KB prompt budget).
  - Proved I1-I8 across 14 debug + 14 release tests (RUSTFLAGS=-D warnings), test_harness 40/40, service-check-test 110/110, local BuildStream aarch64 build of services/audio-dsp/audio-dsp.bst (e9de373f, 21 s, stripped ELF64 463,720 B, 4 files, zero /usr/lib/debug), and service-check paths pass.
  - Handed unpushed 6812b8da + 8a351e8a to os-coordinator for pre-push reading.
- 2026-12-22T18:28Z OS coordinator: two unpushed commits read before their push (6812b8da, the merge of main with the user's number moved to 853; 8a351e8a, stage C1a cut to the lease and the ceiling: 14 files, +2565 -5837, 89 KB of production code). Both signed, no attribution. Read for the rule on notes about hardware: no maker, model, chip or real control name anywhere in the service, its tests or its guest test; 57 comment lines in 2,003 lines of source. Cleared for push on that reading. The reading against I1 to I8 is a separate one, by a reader that did not write the code, started now; its findings go to the Mac coordinator in one batch, and the branch's run comes after them
- 2026-12-22T18:40Z OS coordinator: the independent reading of 8a351e8a is back (build/audio-dsp-review/round3/reader.md, untracked). No path found that writes above the ceiling in steady state; the dB arithmetic checked against a brute force of 200,000 cases; the new ioctl numbers and layouts checked by hand on both architectures; no note on any maker's hardware. Gaps, sent to the Mac coordinator as one batch with a ruling on each:
  - the tests do not pin most of the loop's ordering: eight kinds of line can be removed with the suite green (must fix: a fake whose lease expires and whose clock moves, assertions on whole sequences);
  - a start after a crash that fails before its first ping releases the locks with no hold while the predecessor's lease may be live (read and confirmed by the coordinator; must fix);
  - the shutdown hold is timed on a clock that counts suspend (must fix: monotonic);
  - a change of a control's dB mapping is not acted on; the steady renewal writes before its lapse check; no readback before renewal; an unreadable identity source can end in exit 0 (must fix, each small);
  - accepted with the reason written: an early transient error exits and restarts; the device rule is the whole ALSA class;
  - asked for: a build-time comparison of the ioctl numbers and sizes with the kernel's headers.
  - Order: one commit on top, the coordinator's reading, one push, one run, the outside readings
- 2026-12-22T18:59Z Applied all Round-3 pre-push reader findings (F1-F6, F8, F11, accepted notes, C2 C-header ABI check) in SSH-signed commit ef5b1ae3 on base/audio-dsp (unpushed, on top of 8a351e8a).
  - Total production source + unit + sysusers: 93,507 bytes (91.3 KiB, under 115 KB prompt budget).
  - Verified locally in rouge-base through build/locks/heavy: 29/29 debug + 29/29 release tests (-D warnings), BuildStream services/audio-dsp/audio-dsp.bst (f6397906, 14 s, including C2 _Static_assert check against Linux/ALSA/glibc headers + ELF/anti-mock guards), service-check paths pass, service-check-test 110/110, test_harness 40/40.
  - Handed ef5b1ae3 to os-coordinator for pre-push reading.
- 2026-12-22T19:00Z OS coordinator: the fix commit ef5b1ae3 read before its push (signed, no hardware name; 7 files, +1830 -247, of which 1,489 lines of tests; production code 93.5 KB). Checked by removal, not by reading the test names: in a scratch copy, 18 safety lines removed one at a time, cargo test after each (build/audio-dsp-review/round3/mutate.py). 17 removals fail the suite; one does not: the lapse check after the steady renewal's ping (lib.rs 222). Sent back for that one test; the code itself is as ruled. The push waits for that and for main's cache
- 2026-12-22T19:02Z Amended unpushed Round-3 fix commit to af7e0d6b adding Part C to test_f1_steady_renewal_lapse_after_ping_and_t_before_choice (distinguishing lib.rs:222 from top-of-loop lapse check when stop arrives during a stalled steady-renewal ping). Verified build/audio-dsp-review/round3/mutate.py: 18/18 CAUGHT (0 missed) and 29/29 debug + release tests pass (-D warnings). Holding push until os-coordinator says main's cache is warm.
- 2026-12-22T19:03Z OS coordinator: the amended fix commit af7e0d6b read (tests only, +35 -1, signed) and the 18 removals rerun against it: 18 of 18 fail the suite, baseline green. The pre-push reading is done. Its push, one run naming [accounts], waits only for the x86_64 image job of run 51143501673 to save its cache entries; then the two outside readings on the head, mine at the merge
- 2026-12-22T19:04Z OS coordinator completed pre-push reading on af7e0d6b (#2841): independently reran all 18 removals (18/18 caught, baseline green). Pre-push reading done; holding push until base/next (run 51143501673) x86_64 image job saves its cache entries.
