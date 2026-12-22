---
id: T463
title: Apple Silicon Touch ID D-Bus service (hardware/apple/biometrics)
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-22
updated: 2026-12-22T11:50Z
---

## Goal

Build a zero-dependency MIT Rust Touch ID D-Bus daemon under `hardware/apple/fprintd/` speaking directly to Linux 7.4.0's `/dev/sep-bio` v5 ioctl interface (no subprocess wrapper) and exposing our own `io.rouge.Biometrics` interface (enroll, verify, list, delete, cancel, status — no `net.reactivated.Fprint` / PAM compatibility promised, and no wiring into sign-in, folder unlock, or approvals until the owner decides what a fingerprint unlocks).

Requires explicit per-method caller authorization (peer UID / seat checks), os-coordinator review, and both outside security readings before merging onto main.

## Done when

- [ ] Implement direct `/dev/sep-bio` v5 backend and `io.rouge.Biometrics` D-Bus service with explicit caller authorization in `hardware/apple/fprintd/` (pure MIT, zero external crates, unit and mock tests)
- [ ] Pass os-coordinator review, both outside security readings, and variant=apple CI build
- [ ] Verify live fingerprint enrollment, verification, deletion, and lockout handling on bare-metal M1 Linux 7.4.0

## Log

- 2026-12-22T09:49Z Live bare-metal M1 verification of rouge-biometrics-apple (io.rouge.Biometrics) on Linux 7.4.0:
  - Built stripped 390 KiB pure-MIT zero-crate binary; offline suite passed (14/14 default, 19/19 mock feature, 0 mock strings in release)
  - Verified live against hardware /dev/sep-bio v5 on bare-metal M1: Status() reports live sensor state (interface-version=5, sensor-present=true, capacity=3, enroll-stages=36, enrolled-count=0, locked-out=false)
  - Verified per-method caller authorization live over dbus-broker: active seat0 user inside user-1000.slice allowed for Status and own-UID ListEnrolled/VerifyStart, rejected on cross-UID ListEnrolled(0), rejected at bus policy on EnrollStart/Delete, and rejected when invoked outside user-1000.slice
  - Next step: confirm service/unit path and capability boundary with os-coordinator, then stage on base/variant-apple for pre-push review and both outside security readings
- 2026-12-22T11:50Z Upgraded to non-root rouge-apple-biometrics (UID 851) + zero-PID-reuse ProcessFD/PIDFD_GET_INFO caller auth and staged on base/variant-apple (b1c8c2e7 + 5ca774e1, unpushed):
  - Replaced PID lookup and /proc reads with dbus-broker GetConnectionCredentials ProcessFD (SCM_RIGHTS + MSG_CMSG_CLOEXEC) + Linux 7.4 PIDFD_GET_INFO + bounded O_NOFOLLOW user-slice cgroup walk, enabling ProtectProc=invisible
  - Verified live on bare-metal M1: systemd-analyze security 1.1 OK, 2.6M RAM, Uid=851, CapEff=CapBnd=CapAmb=CAP_SYS_ADMIN only, all allow/deny/cross-UID/out-of-slice/DeleteAll tests pass
  - 19/19 default + 24/24 mock tests pass (debug + release, -D warnings, 390 KiB stripped ELF, 0 mock strings, 0 external crates); awaiting os-coordinator pre-push clearance
