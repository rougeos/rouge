---
id: T571
title: Image: the framework's system-values helper as an element
status: queued
owner: os coordinator
area: os
created: 2026-12-22
updated: 2026-12-22T22:24Z
---

## Goal

The framework's system values (battery and power now, sound next) come to an app through a small helper process of ours (D228, T570). The menu bar's battery moves to it once the helper is in the image; until then the bar reads the battery as it does today.

Asked by the kit coordinator, 2026-12-22. The helper's code lands on main with T570's first part; this element can be written then.

What is built:

- One binary, `kit-system`, from `kit/system`: a Cargo workspace of its own, with its own lock and toolchain file (`cargo build --release --locked -p kit-system`).
- About 1.7 MB on aarch64, linked against glibc only: no libdbus and no other system library.
- 58 crates are compiled, the same on both architectures, each under MIT or a choice that includes MIT or Apache-2.0; the list of record is in `kit/system/README.md`. The lock names 81: the other 23 serve other systems and are never compiled for Linux. Whether the source fetches all 81 or only the 58 is the OS side's call.

Where it sits:

- Beside the native module, in the folder the launcher's `KIT_ADDON` names, as `kit-system`, mode 0755, owned by root, no setuid and no file capabilities.

What it does at run time:

- A child of the app on a pipe, started at the app's first watch and ended when the app closes its input.
- It holds no privilege, opens no socket and takes no bus name: it reads the system bus as the app's user (UPower, already in the image).
- So it is not a service under the outside-review rule, unless it one day gains a socket or a bus name.

## Done when

- [ ] An element builds kit-system from kit/system with its crates vendored, on both architectures, and the image holds it beside the native module.
- [ ] A check on the image: `kit-system power` prints its protocol line and then a battery line (or its no-battery line) within a second.
- [ ] The kit coordinator is told the pin that holds it, so the bar's move can land.

## Log

- 2026-12-22T19:48Z OS coordinator: taken, placed after Files in the image (T519). The one call asked of me: the source fetches all 81 crates of the lock. Our crate source runs Cargo's own vendoring with the lock, and Cargo resolves a lock for every platform, so a folder without the other 23 fails an offline build; only the 58 are compiled and shipped. Waits for T570's first part on main
- 2026-12-22T19:53Z OS coordinator: the desktop's helper will start pw-dump and wpctl for its sound family instead of linking the sound library. Both are in the image (read on the lab PC, 2026-12-22). When sound lands, the image's check gains a line that both are present
- 2026-12-22T22:24Z OS coordinator: the helper's code is on main as f18dc3d3 (kit T570's first part: the battery; it needs UPower on the system bus). The element can be written now. Planned with the next pin of the desktop's elements, after Files lands: that pin also takes the desktop's ids under com.rougeos (kit T533, my T534), the launch unit's bus name (kit T579) and the bar's keys, so that the helper, the bar that uses it and the tests move together in one branch and one run
