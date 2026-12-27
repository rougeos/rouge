---
id: T2159
title: Settings — Let each person turn off checks for network sign-in pages
status: in-progress
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T18:30Z
parent: T498
---

## Goal

Follow OS T751 and the desktop Wi-Fi work in T1897. Settings changes the signed-in person’s preference. The desktop owns the automatic checks and the separate sign-in window. Cosmos does not handle it.

Start with checks on for a person who has never chosen. When checks are off, keep the manual action in the menu available. A network connection alone says nothing about internet access. Leave the choice of a server to T751.

## Done when

- [ ] Agree with Kit on one preference shared with the desktop. Check a first read, a saved off choice, an unreadable choice, a failed write and a second account.
- [ ] After the Settings design review, verify in the installed session that an off choice survives restart, automatic checks stop and an explicit request still works.

## Log

- 2026-12-27T18:22Z started
- 2026-12-27T18:22Z OS proposes an optional time of the last check since boot. Asked which clock to use and confirmed Settings will never schedule checks. Requested one shared preference from Kit.
  - A missing preference at first use and a failure to read a saved choice need separate handling. Leave the choice of a server with OS T751.
- 2026-12-27T18:22Z blocked: Waiting for the per-person preference shared with the desktop through Kit and the Settings design in T372.
- 2026-12-27T18:23Z OS confirmed that an unreadable choice suppresses automatic checks and shows as unknown in Settings. Only a genuinely absent preference starts on.
  - The service reports internet_checked in whole CLOCK_BOOTTIME seconds. It clears that field on every join and wake until a new answer arrives.
- 2026-12-27T18:29Z Kit T2160 will supply one preference through Kit System for both Settings and the network menu. T2161 owns the separate window. The menu waits while locked and checks after unlock.
  - The keyboard example retains a previous value when a file becomes unreadable, and drops a wrong-typed field. Here either path could enable checks when the saved choice is unknown. Asked Kit to publish an explicit unknown even after an earlier successful read.
- 2026-12-27T18:30Z unblocked: Kit confirmed the source will follow its settings helper. Try the Settings controller with generated replies while the shared implementation is being built.
- 2026-12-27T18:30Z assigned: apps-disk-queue
- 2026-12-27T18:30Z started
