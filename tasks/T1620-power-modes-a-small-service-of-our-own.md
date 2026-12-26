---
id: T1620
title: Power modes: a small service of our own
status: in-progress
owner: t1186-power-modes
area: os
created: 2026-12-26
updated: 2026-12-26T14:05Z
blocked: The coordinator reads the branch; then both outside readings
parent: T1186
---

## Goal

The power modes (power saver, balanced, performance) come from a small service of our own, in place of power-profiles-daemon.

The owner in T1186, 2026-12-26: "Does it really make sense to use that program as base or should we do a rewrite inspired by it (clean room) like we did for sound?"

It covers what neither the program nor a small fork gives us cleanly: computers with only two modes, such as the MacBook Air, and a processor that leans a little more to speed while plugged in (T1575), so that apps scroll smoothly.

Clean room: whoever writes it reads the kernel's public documentation, the public description of the interface and our own measurements, never the source of that program.

## Done when

- [ ] The menu and any other program that asks the old interface get the same answers as before, tried with the tests of today
- [ ] A computer with two modes offers two, and one with none has no such name on the bus
- [ ] While plugged in and balanced, an Intel processor leans to speed by the value measured in T1575, and nothing changes on battery
- [ ] No GPL source is in the repository or was read by the author, and the old program is out of the image
- [ ] Read by both outside harnesses before it lands (it runs as root), and green in a full run

## Log

- 2026-12-26T11:53Z started
- 2026-12-26T11:53Z Reading done: our page, unit, G15, service.md, the kernel's documentation, the interface's public page. No source of the old program opened.
- 2026-12-26T12:00Z Observed the packaged daemon from outside (throwaway container, plain files for /sys): modes, values, two-mode cases, errors, a change made by the firmware.
  - Design written: build/t1620/design.md (local). No code yet.
- 2026-12-26T12:00Z blocked: The coordinator reads the design before any code
- 2026-12-26T12:04Z Design accepted by the coordinator, with a simplification (the ACPI file alone where it is there; no Landlock). Building on base/power-modes.
- 2026-12-26T12:04Z unblocked
- 2026-12-26T12:46Z Code, unit, rules, docs, G15 and the sleep script written on base/power-modes. Waiting for a slot of the shared build lock to compile.
- 2026-12-26T12:55Z Waiting 37 minutes so far for one of the three slots of the shared build lock (the crate's tests).
- 2026-12-26T13:37Z Waiting again for a slot of the shared build lock (release build, lint, pinning the crates): about 30 minutes so far.
- 2026-12-26T13:50Z Crate: 17 tests and clippy clean. The real unit in a Linux machine passed the image test's parts that need no screen; found and fixed there: as PID 1 the service did not end when asked. Now waiting for a lock slot to pin the crates.
- 2026-12-26T14:05Z Committed on base/power-modes (signed, local, not pushed). Not done: the Apple variant's drop-in (the device's path differs per chip and is not in any document), an image build, the parts of G15 that need a session at a screen.
  - The coordinator reads it next.
- 2026-12-26T14:05Z blocked: The coordinator reads the branch; then both outside readings
- 2026-12-26T14:05Z A platform profile the unit does not open is no longer offered (else a Mac without its drop-in would list modes that cannot be set). Testing again, behind the shared lock.
