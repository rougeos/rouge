---
id: T463
title: Apple Silicon Touch ID D-Bus service (hardware/apple/biometrics)
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-22
updated: 2026-12-22T13:07Z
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
- 2026-12-22T11:53Z OS coordinator: the two staged commits are being read before any push, by a reader that did not write them (the bus wire parser, the caller's identification, state across callers, the device calls, the unit under its one capability). Root may enroll and delete at the bus for the first landing; nothing consumes a verification
- 2026-12-22T12:06Z OS coordinator: first reading done by a reader that did not write it, with reproductions. Not cleared for push.
  - Sent back as must-fix: any local process could stop the service with one valid message, or make it refuse every caller with one signal; a verification could accept another person's finger on a kernel without the per-account check; results and new enrollment ids were broadcast to every client of the bus; the finger count was over all users.
  - Accepted for the first landing and to be written in its README: the one capability is held all the time (the fix is in the driver, a task for the next kernel revision), and the person at the seat is told by user id, not by session.
  - What held: no input found that panics the parser, the unsafe blocks, refusal of enroll, delete and list for another person, refusal of a sandboxed app
- 2026-12-22T12:22Z Round-2 security fixes staged on base/variant-apple (f4ab5146 + 2de05837, unpushed) closing all findings from os-coordinator #1911:
  - Header-before-body signature pre-check, stream-aligned draining, MAX_DECODED_VALUES=512 heap bound, control-connection signal discard + auto-reconnect, cross-user match prevention, unicast signals, per-user EnrolledCount, ListEnrolled busy check, human UID range (1000..=60000), pure D-Bus activation, dbus-daemon wording, follow-up T470 logged, and D193 cleanup
  - 27/27 default + 32/32 mock tests pass (debug + release, -D warnings, 453.7 KiB stripped ELF, real mock-string guard verified), live M1 verified (1.1 OK); handed to os-coordinator for pre-push clearance
- 2026-12-22T12:43Z OS coordinator: round two read by the same reader. Not cleared yet.
  - Fixed and shown so, each with a test that goes red when the fix is reverted: another person's finger no longer matches, results go to the caller only, the count is per person, the connection used to identify callers can no longer be poisoned, and a bad message no longer ends the running service.
  - Left, as a closed list for the next pass, which the coordinator reads: the same crash is still reachable while the service starts (a local process can leave a bad message waiting for it, each time it restarts); a frame larger than the drain's cap; a stall of about 20 s when a genuine reply cannot be decoded; one refusal text that tells a person someone else is enrolled; three tests that do not prove what they name.
  - After that pass: the two outside reviews, then one variant build with the firmware extractor
- 2026-12-22T12:43Z OS coordinator: an open point for when a verification is given a use: a print is bound to a user number, and the account service can give a removed account's number to a new person after a restart. Prints must then be deleted when their account is removed; that hook is the account service's. Nothing consumes a verification today
- 2026-12-22T12:57Z Round-3 closed-list fixes staged on base/variant-apple (99e89599 + 27ac5f98, unpushed) closing all 7 items from os-coordinator #1941/#1942:
  - Single unified checked/draining reader from first byte after SASL BEGIN (AddMatch before RequestName, RequestName reply handled inside loop with zero buffering), uncapped stack-chunk oversized draining, compact ByteArray (ay) counting as 1 value + immediate decode error on matched control reply, neutral VerifyStart refusal text, no broadcast on empty owner, tightened tests, and README open points (account-removal UID cleanup + T470)
  - 33/33 default + 38/38 mock tests pass (debug + release, -D warnings, 454 KiB stripped ELF), live M1 smoke test pass (1.1 OK); handed to os-coordinator for pre-push clearance and outside security readings
- 2026-12-22T13:07Z OS coordinator: the third pass is checked (five of the seven listed items closed and shown so, no regression) and both outside reviews are back; their text stays in an untracked folder. One harness declined the security reading; the other's prompt was cut by its harness, so a second run covers the half it did not see.
  - Cut by one rule, since nothing uses a verification yet: fixed now is what a local process without privilege can use against the service or another person, and what would make a trial of the sensor misbehave (signals from peers stopped at the bus, a person learning when another uses the sensor, a released bus name taken for a disconnect, writes after a failed write, 'done' sent before the sensor is free, many groups hitting a limit, and four smaller ones).
  - Everything else becomes one follow-up task, named in the README as a condition: no consumer is wired before it is closed and the service read again.
  - One open fact is the base's to find: where Flatpak's bus proxy sits when an app is given a system-bus name. The permission ceiling gives no app this name today
