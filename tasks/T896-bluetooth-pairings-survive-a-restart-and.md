---
id: T896
title: Bluetooth pairings survive a restart, and one writer for the keyboard's light
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T15:59Z
parent: T197
---

## Goal

Two faults that an account notices, both a few lines (T197, steps 1 and 4).

A paired Bluetooth device is forgotten at every restart: BlueZ keeps its pairings in memory. They belong in the machine's encrypted area (D35).

UPower lets any program of anyone set the keyboard's light. The power service (T601) is to be the only writer.

## Done when

- [ ] A pairing survives a restart, with nobody signed in
- [ ] If the machine's area does not open, Bluetooth still starts
- [ ] An account's call to UPower's keyboard light is refused, and the login service's own way still works

## Log

- 2026-12-23T15:47Z started
- 2026-12-23T15:47Z Branch base/bluetooth-pairings, from main. First: how the machine area's folders are made and mounted, on main and on base/computer-answers (T863), so that both take one way.
- 2026-12-23T15:50Z The way: BlueZ takes its folder from systemd, so one drop-in moves it to shared/bluetooth in the machine's area, in the shape of base/computer-answers. No program and no mount. With the area closed, systemd makes the same folder in memory.
  - BlueZ also writes down every device a scan finds nearby. Those that were never paired are removed at each start, so that no lasting list of other people's devices is kept.
  - The check pairs two virtual controllers for real (btvirt, BlueZ's own, in the TEST image alone). It is seen to fail in a VM first, then one push.
- 2026-12-23T15:59Z The change and its checks are written, not tried yet: BT1 to BT3 (group machine) and G12 (in G7, group graphics).
  - The new elements load in BuildStream. The virtual controllers compile. The test disk from main is being made in the Mac VM, where the checks must first fail on the image as it is.
