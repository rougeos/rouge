---
id: T463
title: Apple Silicon Touch ID D-Bus service (hardware/apple/fprintd)
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-22
updated: 2026-12-22T09:19Z
---

## Goal

Build a zero-dependency MIT Rust Touch ID D-Bus daemon under `hardware/apple/fprintd/` speaking directly to Linux 7.4.0's `/dev/sep-bio` v5 ioctl interface (no subprocess wrapper) and exposing our own `io.rouge.Biometrics` interface (enroll, verify, list, delete, cancel, status — no `net.reactivated.Fprint` / PAM compatibility promised, and no wiring into sign-in, folder unlock, or approvals until the owner decides what a fingerprint unlocks).

Requires explicit per-method caller authorization (peer UID / seat checks), os-coordinator review, and both outside security readings before merging onto main.

## Done when

- [ ] Implement direct `/dev/sep-bio` v5 backend and `io.rouge.Biometrics` D-Bus service with explicit caller authorization in `hardware/apple/fprintd/` (pure MIT, zero external crates, unit and mock tests)
- [ ] Pass os-coordinator review, both outside security readings, and variant=apple CI build
- [ ] Verify live fingerprint enrollment, verification, deletion, and lockout handling on bare-metal M1 Linux 7.4.0
