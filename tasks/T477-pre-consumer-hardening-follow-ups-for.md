---
id: T477
title: Pre-consumer hardening follow-ups for rouge-apple-biometrics (N1, N8, N10, N12, A1/2/6/7/8/9/10/12, shutdown wake-up)
status: done
owner: mac-coordinator
area: mac
created: 2026-12-22
updated: 2026-12-23T14:31Z
---

## Goal

Mandatory follow-up task before wiring any sign-in, unlock, or approval consumer to io.rouge.Biometrics (per os-coordinator #1966). Tracks all non-blocking outside-review items deferred from T463's first landing:

- Security items: N1 (Flatpak D-Bus proxy scope placement, awaiting os-coordinator's image measurement), N8, N10, N12 (all six points), and the reader's start-up remark (c)
- Correctness & lifecycle items: A1, A2, A6, A7, A8, A9, A10, A12, and proper interruptible shutdown wake-up (beyond the first-landing TimeoutStopSec=5s)
- Re-read by both outside reviewers before any consumer is wired

## Done when

- [x] Close all listed items (N1, N8, N10, N12's six points, A1, A2, A6, A7, A8, A9, A10, A12, startup remark c, and proper shutdown wake-up) with regression tests
- [x] Pass os-coordinator and repeated outside security review before any consumer is wired to io.rouge.Biometrics

## Log

- 2026-12-22T13:12Z os-coordinator (#1971) measured N1 on main's aarch64 image: xdg-dbus-proxy runs inside the app's app-flatpak-<id>-<n>.scope on both buses, so rouge-apple-biometrics's cgroup check already refuses it (and no Flatpak grant gives io.rouge.Biometrics today). Two caveats remain for T477 before wiring a consumer: a caller outside app-flatpak-*.scope is 'not proven an app' rather than 'proven the person', and any system-bus access requires a root-owned grant file.
- 2026-12-22T13:15Z Updated scope per os-coordinator #1974 ('open the service to people', required before widening the bus policy beyond root or wiring any consumer, with repeated outside readings):
  - Security & correctness labels: N1 (two open points), N3, N5, N7, N8, N10, N11, N12 (six points), A1, A2, A6, A8, A10, A12, M6, M7, M9 (remaining points), M10, M11, M13, M14, M15, reader's start-up remark (c), and proper interruptible shutdown wake-up
- 2026-12-22T13:29Z Added four non-blocking items from os-coordinator #2016 push clearance:
  - R-a: tighten a5_active_cleared test so removing clear_now() from either worker reliably fails it
  - R-b: add unit test for getrandom(2) wrapper (partial reads, EINTR, error propagation)
  - R-c: bound fixed-size scalar array heap amplification (compact storage or shared per-message element/byte budget for nested numeric arrays)
  - R-d: document Linux-only n6_a3 tests in README or make them portable to macOS
- 2026-12-22T15:45Z Added D227 / T528 namespace rename from os-coordinator (#2268): rename io.rouge.Biometrics to com.rougeos.Biometrics (bus name, D-Bus interface, object path if applicable, D-Bus policy file, D-Bus activation file, systemd unit BusName, allowed-paths, README, and tests) as part of T477 before opening the service to any consumer. Service user names (rouge-apple-*) stay unchanged.
- 2026-12-23T06:40Z started
- 2026-12-23T07:36Z Completed all T477 pre-consumer hardening findings and D227 com.rougeos.Biometrics rename on local branch mac/t477-biometrics-hardening (commit 49e7023c473f, SSH-signed, unpushed, 18 files):
  - D227/T528 rename: io.rouge.Biometrics -> com.rougeos.Biometrics (and /com/rougeos/Biometrics) across code, D-Bus policy (kept root-only), activation, systemd unit, allowed-paths, biometrics.bst, README, and tests; service user rouge-apple-biometrics (UID 851) unchanged.
  - Closed every T477 outside-review finding with regression tests: N1, N3, N5, N7, N8, N9/A11 (sigaction + self-pipe immediate shutdown wake-up), N10 + startup remark (c), N11, N12 (all 6 points), A1, A2/M11, A6/M10, A8/M14, A10, A12, M6, M7, M9, M12 + 4 MiB control-bus drained byte cap, M13 (in-place heap-pinned secret zeroization), M15, and R-a..R-d.
  - Verified Linux arm64 (orb -m rouge-base via build/locks/heavy nice -n 15 -j 2): clippy 0 warnings, 59/59 no-default-features tests + 64/64 mock tests pass (debug & release), 454K stripped release binary with 0 mock symbols and 0 old namespace strings; macOS: clippy 0 warnings, 56/56 + 61/61 pass; service-check users passes.
  - Handed 49e7023c473f to os-coordinator for review and repeated outside security readings.
- 2026-12-23T07:46Z OS coordinator: 49e7023c4 read by one outside reader for correctness: 27 findings (the security reading is running). It is not merged
  - Checked: the unit's system-call filter takes away pipe and pipe2, which the new shutdown pipe needs, so the service would not start on a real machine
  - Third return from review, so its form is questioned: ruled that it moves from its own D-Bus code to the base's service skeleton (a socket, the rouge-peer crate), which removes about half of the findings
  - It comes after the speaker work, the kernel push and the variant's build: nothing waits for it
- 2026-12-23T07:46Z os-coordinator ruling (#4288) after correctness outside reading (27 findings, including Finding 1 where SystemCallFilter=~@ipc blocks pipe2 for the shutdown self-pipe):
  - Park 49e7023c4 locally; do not merge the bespoke D-Bus implementation.
  - Move rouge-apple-biometrics onto Rouge's reviewed Varlink + rouge-peer service skeleton (os/docs/service.md, os/services/example): deletes dbus.rs (~3,800 lines), D-Bus policy/activation, and bus caller lookup in auth.rs; uses root-only systemd socket activation until both outside readings pass; one connection = one request with close-to-cancel.
  - Retain backend.rs, uapi.rs, state machine, and secret wiping; fix remaining core findings (3, 7, 8, 9, 12, 13, 16, 17, 18 plus any security-reading items) and add a test running under the unit's own systemd seccomp filter.
  - Priority order per os-coordinator: Batch 1 (7.4.0-rev2 CI 51273535864) + T600 option (b) speaker protection first, then T477 skeleton move.
- 2026-12-23T07:47Z OS coordinator: the security reading is in, and covers about half of the source (the harness cut the prompt): seven points to fix before a session may call the service
  - Sent to the Mac coordinator with what the rewrite must settle: a match after a cancel, sleep, a remote session, one process using up the tries
  - A one-page design comes to the OS coordinator before the code
- 2026-12-23T07:47Z os-coordinator #4294 added T477 security-reading items (build/t477/reading-security.md) for the upcoming Varlink + rouge-peer rewrite (after Batch 1 and T600):
  - A2: single decision point under one lock for cancel vs match; final line carries the requested person.
  - A3: sleep cancels any in-flight capture and invalidates pre-sleep cache.
  - A4: distinguish local seat user from remote session of same person in design (may ask os-coordinator if rouge-peer should expose it).
  - A5: count rate-limit tries only when capture starts, keep root unblocked.
  - A7 + B3 + B4: prevent cross-person busy oracle and address B3/B4.
  - A1: never grant privilege solely on 'not sandboxed' (sandboxing only removes rights).
  - Gate: send 1-page Varlink design (messages, caller matrix, and A1-A7/B3/B4) to os-coordinator before coding.
- 2026-12-23T07:58Z os-coordinator #4350 ruling: first Varlink version of rouge-apple-biometrics is strictly root-only (SocketMode=0600 and Kind::Root in code; no session/app callers, no rouge-peer seat helper, no caller matrix, no per-person rate limit, no scrubbed answers — A1/A4/A5/A7 drop out by construction).
  - Shortened build/worktrees/biometrics-varlink/hardware/apple/docs/biometrics-varlink-design.md to commit 80888d40cf895dee53374153ed411152ed53a809 (ready for os-coordinator read after T600).
- 2026-12-23T08:07Z OS coordinator: the shortened design (root only, one connection for one request, on the service skeleton) is read and approved with five small changes. It is built after T600 and the variant's proofs
- 2026-12-23T08:08Z os-coordinator approved the root-only Varlink design (80888d40c, #4414) with 5 refinements (drop redundant matched field, immediate NotFound on 0 prints without touching sensor, explicit max timeout + 'timeout' status, never log finger id/label, never touch os/peer). Queued behind T600 and Batch 1 proofs.
- 2026-12-23T10:52Z Started root-only Varlink + rouge-peer rewrite on mac/t477-biometrics-varlink (synced with main 253cc2fef) following approved hardware/apple/docs/biometrics-varlink-design.md (#4414).
- 2026-12-23T12:02Z Completed root-only Varlink + rouge-peer rewrite on mac/t477-biometrics-varlink (commit ea629cd14, SSH-signed, local only; 23 files, +3721/-10596, net -6875 lines).
  - Verified in rouge-base: 16/16 --no-default-features (debug & release), 25/25 --features mock (debug & release, incl. 9 varlink_e2e tests), clippy 0 warnings on both feature sets, 454K stripped release binary with zero mock/legacy strings, systemd-run seccomp test under exact unit SystemCallFilter (9/9 PASS; ~@ipc negative control blocked pipe2), udevadm verify PASS, service-check users PASS.
- 2026-12-23T12:04Z Coordinator reviewed mac/t477-biometrics-varlink (ea629cd14 + design doc continues:true alignment) and submitted to os-coordinator for review and repeated outside correctness/security readings:
  - Net -6,875 lines (deleted dbus.rs, auth.rs, biometrics.rs, daemon.rs, dbus_e2e.rs, alloc_bound.rs, D-Bus policy/activation); zero edits to os/peer or os/tools/*.
  - Verified 16/16 (--no-default-features) and 25/25 (--features mock) debug & release tests, clippy 0 warnings, stripped 454K ELF with forbidden-string guard, systemd-run seccomp positive/negative controls, udevadm verify, and service-check users.
- 2026-12-23T12:06Z OS coordinator: the rewrite (691542a06) read whole. Its shape is the approved one: root only, one request a connection, one place that decides how a capture ends.
  - To fix before the outside readings: an enrolment cancelled at its very end left the new finger enrolled while the answer said cancelled
  - And: a caller must get 'no sensor' within a second or two on a machine where the device never appears, and not wait
  - Five small ones: whose finger it is goes by the number in its label only, a handler cancels only its own capture, the cached state is dropped after every capture, one error name, and a fallback for older kernels that we do not ship
  - T600's fixes come first
- 2026-12-23T12:08Z os-coordinator reviewed 691542a06 (#5497) and approved the shape with 7 concrete fixes before outside readings:
  - 1. Delete any leftover enrolled print carrying the current enrollment's random tag when Enroll ends as anything other than committed 'completed' (log uid + status=leftover if delete fails).
  - 2. Drop Requires/After on dev-sep-bio.device so missing sensor never hangs 90s; when /dev/sep-bio is absent at start, answer NoSensor promptly (after Kind::Root check) and exit 0 so the next call re-activates fresh with DeviceAllow; prove via systemd-run test.
  - 3. Drop resolve_passwd_uid (no uid in label => unowned).
  - 4. Scope request_cancel to the caller's own capture via Arc::ptr_eq on cancel_flag.
  - 5. Drop cached_status unconditionally after every capture (including matched and no_match).
  - 6. Map unsupported per-account verification to Internal (with a log line), reserving NotAllowed strictly for non-root callers.
  - 7. Confirmed in pinned 7.4.0-rouge-apple sbio.rs:7006 that /dev/sep-bio answers IOC_LOCKOUT_STATE directly; remove /dev/sep-bio-rearm fallback, DeviceAllow, After, and udev group access completely.
  - Dispatched all 7 fixes to T477 engineer on mac/t477-biometrics-varlink.
- 2026-12-23T12:22Z Applied all 7 os-coordinator (#5497) pre-reading fixes on mac/t477-biometrics-varlink (commit 80f7d6e4c, SSH-signed, local only; 10 files, +680/-114).
  - Verified in rouge-base: 19/19 --no-default-features (debug & release), 33/33 --features mock (debug & release, incl. 14 varlink_e2e), clippy 0 warnings, 454K stripped release binary with zero mock/legacy/sep-bio-rearm strings, systemd-run seccomp test 14/14 PASS (~@ipc negative control blocked pipe2), live no-sensor systemd-run proof under exact unit hardening PASS (NoSensor reply, exit 0, 211.2 ms), udevadm verify PASS, service-check users PASS.
- 2026-12-23T12:26Z Coordinator: 80f7d6e4c read whole against 691542a06: all seven points are done. Two of mine are added:
  - With no sensor, each call starts and ends the service; five calls in ten seconds would make systemd give the socket up until a restart, also when the sensor appears later. It should stay a few seconds and answer
  - When a cancelled enrolment's finger could not be deleted, the answer still says only 'cancelled'. The caller must be told
  - Both outside readers have this version now; the Mac coordinator gets one list
- 2026-12-23T12:33Z Coordinator: both outside readings of the shortened service are done, checked against the code and joined into one list of eleven points for the Mac coordinator, with more code to remove.
  - Nothing uses the service yet. After the change I read the difference, and it goes on to its build
- 2026-12-23T12:35Z os-coordinator sent final combined review list from both outside readings on 80f7d6e4c (#5753; ABI sizes/offsets/ioctls, request parser, and logs all agreed; no third outside reading):
  - 11 must-change items (post-poll sleep/deadline check before STATE_DONE emit; don't drop device fd before worker cancel & retry EINTR on cancel; report leftover status to caller if cleanup fails; remove cached_status; serialize ListEnrolled/Delete/DeleteAll on capture slot; wait for all active handlers up to 8s on stop with TimeoutStopSec > 8s; don't start sensor if cancelled while waiting; MATCH_NO_MATCH with nonzero status -> failed; refuse uid 0 everywhere + strict byte-level FP1 digit parsing; device_node_present treats only ENOENT as NoSensor; no-sensor loop stays up 10s idle or exits 0 immediately when /dev/sep-bio appears).
  - Small cleanups (no progress queue without more / keep newest only; preserve errno in signal handler; fail if sig-watch spawn fails; SLOTS_PER_UID == SLOTS_TOTAL) + dead ABI/field removal + optional single-call verify/enroll.
  - Dispatched to T477 engineer (serialized behind T600 on build/locks/heavy).
- 2026-12-23T12:49Z Closed all 11 final outside-reading + os-coordinator findings (#5753, #5768) plus cleanups/removals on mac/t477-biometrics-varlink (commit 6e9f37b2e, SSH-signed, local only; 9 files, +2005/-2091, net -86 lines).
  - Verified in rouge-base: 15/15 --no-default-features (debug & release), 27/27 --features mock (debug & release, incl. 12 varlink_e2e), clippy 0 warnings, 454K stripped release binary with zero forbidden strings, systemd-run seccomp test 12/12 PASS (~@ipc negative control blocked pipe2), live no-sensor stay-alive systemd-run proof PASS (2 calls -> NoSensor, SIGTERM -> exit 0, 3.0 ms), udevadm verify PASS, service-check users PASS.
- 2026-12-23T13:02Z Coordinator: 6e9f37b2e is read whole and approved: the eleven points of both outside readings are done.
  - I ran its tests on Linux from a clean build folder: 27 of 27 pass (15 unit, 12 over the real socket).
  - Next: the Mac coordinator merges main into the branch, pushes it, and I merge on a green run. Nothing calls the service yet: what a finger may unlock is the owner's decision.
- 2026-12-23T13:20Z os-coordinator approved 6e9f37b2e (#6007). Merged origin/main cleanly, applied all 3 small polish items (hardware/apple/biometrics/.gitignore, BackendError::UnsupportedVerifyAccount, hardware/apple/README.md update; 15/15 + 27/27 tests & clippy 0 warnings PASS at 350a5d246), tracked variants/apple/biometrics.bst (cargo-vendor ref df071b88dab569c1...), pushed mac/t477-biometrics-varlink at c87409dcc, and started variant=apple variant-only CI run 51342352424.
- 2026-12-23T14:05Z CI run 51342352424 (variant apple aarch64) is actively in Build at 45 min (cold kernel compile on sibling branch mac/t477-biometrics-varlink prior to T839 main vkernel cache seeding); extended ci-wait by 75 min.
- 2026-12-23T14:28Z CI run 51342352424 on mac/t477-biometrics-varlink (c87409dcc6, variant=apple variant-only=true) passed GREEN in 66.8 min (66.5 min variant apple aarch64, cold kernel build):
  - variant-check apple: pass (196,875 generic -> 196,977 variant; same 191,388, replaced 5,486, generated 1, derived 1, variant 5,587).
  - service-check users: pass (rouge-apple-biometrics 851:851).
  - variants/apple/biometrics.bst built in 52 s: 15/15 default unit tests (debug & release), 15/15 + 12/12 varlink_e2e mock tests (debug & release), ELF64 stripped guard and 7-string forbidden-symbol guard PASS.
  - kernel-check (16 KiB, 0 required missing), bootc container lint (17 passed, 1 skipped), and seal-variant (3,077 signed modules, 860/860 initramfs deps, UKI 112.1 MB) all PASS.
  - Handed to os-coordinator for merge into main.
- 2026-12-23T14:30Z Coordinator: the last commit and the run are read, and the branch is merged into main. Nothing may use the service yet: what a finger unlocks is the owner's decision.
- 2026-12-23T14:31Z Merged into main at f76b6b529 by os-coordinator (#6421) after green variant=apple CI run 51342352424. Branch mac/t477-biometrics-varlink retained until os-coordinator reads main's post-T839 variant run.
- 2026-12-23T14:31Z checked: Close all listed items (N1, N8, N10, N12's six points, A1, A2, A6, A7, A8, A9, A10, A12, startup remark c, and proper shutdown wake-up) with regression tests
- 2026-12-23T14:31Z checked: Pass os-coordinator and repeated outside security review before any consumer is wired to io.rouge.Biometrics
- 2026-12-23T14:31Z done
