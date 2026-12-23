---
id: T477
title: Pre-consumer hardening follow-ups for rouge-apple-biometrics (N1, N8, N10, N12, A1/2/6/7/8/9/10/12, shutdown wake-up)
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-22
updated: 2026-12-23T12:02Z
---

## Goal

Mandatory follow-up task before wiring any sign-in, unlock, or approval consumer to io.rouge.Biometrics (per os-coordinator #1966). Tracks all non-blocking outside-review items deferred from T463's first landing:

- Security items: N1 (Flatpak D-Bus proxy scope placement, awaiting os-coordinator's image measurement), N8, N10, N12 (all six points), and the reader's start-up remark (c)
- Correctness & lifecycle items: A1, A2, A6, A7, A8, A9, A10, A12, and proper interruptible shutdown wake-up (beyond the first-landing TimeoutStopSec=5s)
- Re-read by both outside reviewers before any consumer is wired

## Done when

- [ ] Close all listed items (N1, N8, N10, N12's six points, A1, A2, A6, A7, A8, A9, A10, A12, startup remark c, and proper shutdown wake-up) with regression tests
- [ ] Pass os-coordinator and repeated outside security review before any consumer is wired to io.rouge.Biometrics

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
