---
id: T896
title: Bluetooth pairings survive a restart, and one writer for the keyboard's light
status: done
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T23:33Z
parent: T197
---

## Goal

Two faults that an account notices, both a few lines (T197, steps 1 and 4).

A paired Bluetooth device is forgotten at every restart: BlueZ keeps its pairings in memory. They belong in the machine's encrypted area (D35).

UPower lets any program of anyone set the keyboard's light. The power service (T601) is to be the only writer.

## Done when

- [x] A pairing survives a restart, with nobody signed in
- [x] If the machine's area does not open, Bluetooth still starts
- [x] An account's call to UPower's keyboard light is refused, and the login service's own way still works

## Log

- 2026-12-23T15:47Z started
- 2026-12-23T15:47Z Branch base/bluetooth-pairings, from main. First: how the machine area's folders are made and mounted, on main and on base/computer-answers (T863), so that both take one way.
- 2026-12-23T15:50Z The way: BlueZ takes its folder from systemd, so one drop-in moves it to shared/bluetooth in the machine's area, in the shape of base/computer-answers. No program and no mount. With the area closed, systemd makes the same folder in memory.
  - BlueZ also writes down every device a scan finds nearby. Those that were never paired are removed at each start, so that no lasting list of other people's devices is kept.
  - The check pairs two virtual controllers for real (btvirt, BlueZ's own, in the TEST image alone). It is seen to fail in a VM first, then one push.
- 2026-12-23T15:59Z The change and its checks are written, not tried yet: BT1 to BT3 (group machine) and G12 (in G7, group graphics).
  - The new elements load in BuildStream. The virtual controllers compile. The test disk from main is being made in the Mac VM, where the checks must first fail on the image as it is.
- 2026-12-23T16:26Z The checks were tried in the Mac VM on main's image (aarch64), by running the test functions themselves, first on the image as it is and then with the change.
  - As it is: BT1, BT2, BT3 and G12 fail. After a restart the device is unknown. UPower accepts the light call from any account, a background one too.
  - With the change: all four pass. The pairing's record is the same file before and after the restart, and the two devices connect again.
  - Wrong variants fail too: Requires= in place of Wants= stops Bluetooth when the area is closed (BT3), and without the clean-up the stranger's device stays written down (BT2).
  - The trial found a fault in my drop-in: emptying StateDirectory= also sets its mode back to 0755. The folder of keys is 0700 again, and BT1 and BT3 check it.
- 2026-12-23T16:27Z Pushed once: base/bluetooth-pairings, two commits on top of today's main; run 51381556377.
  - 553fa0734 is the change with its checks. 55901b478 only names the branch in the workflow and is not for main.
  - The run builds the x86_64 TEST image and runs BT1 (group machine) and G7 (group graphics) alone. The full run waits for the coordinator to have read the difference.
- 2026-12-23T16:27Z OS coordinator: read whole and accepted: the folder in the machine area, the clean-up at each start, the rule for the keyboard's light, and the four checks.
  - One question went back: that the list of seen devices stays small while the computer runs. Then the full run, and it lands.
- 2026-12-23T16:34Z OS coordinator: the list of seen devices stays as it is. A restart clears it, and nothing small does it better.
  - What does it properly is a limit for each folder of the machine area, which holds for every service there. That is a task of its own.
- 2026-12-23T16:59Z Run 51381556377: BT1, BT2, BT3 and G12 pass (81 s for the three starts of BT1 to BT3).
  - main is merged into the branch, with the measured time written in. The full run, all jobs, is 51388156982 at bdadb64cf.
- 2026-12-23T17:48Z checked: A pairing survives a restart, with nobody signed in
- 2026-12-23T17:48Z checked: If the machine's area does not open, Bluetooth still starts
- 2026-12-23T17:48Z checked: An account's call to UPower's keyboard light is refused, and the login service's own way still works
- 2026-12-23T17:48Z The full run 51388156982 at bdadb64cf is green, every job: 50 integrity tests pass and 4 are recorded.
  - BT1 (the pairing after a restart, with nobody signed in), BT3 (Bluetooth with an area that does not open) and G12 (the keyboard's light) are what the three items above rest on.
  - main has moved since, by no file of the base. The head is with the coordinator.
- 2026-12-23T23:27Z On main in 0e66f5d6d, read whole by the coordinator. Its test is G13 there, G12 is the desktop's.
- 2026-12-23T23:27Z done
- 2026-12-23T23:33Z Landed on main by the coordinator. Its trial VM, its worktree and its local branch are removed; the remote branch is the coordinator's to delete.
