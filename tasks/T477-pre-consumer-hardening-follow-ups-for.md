---
id: T477
title: Pre-consumer hardening follow-ups for rouge-apple-biometrics (N1, N8, N10, N12, A1/2/6/7/8/9/10/12, shutdown wake-up)
status: in-progress
owner: mac-coordinator
area: mac
created: 2026-12-22
updated: 2026-12-23T06:40Z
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
