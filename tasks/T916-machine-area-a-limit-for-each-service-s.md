---
id: T916
title: Machine area: a limit for each service's folder
status: done
owner: t916-limits
area: os
created: 2026-12-23
updated: 2026-12-24T09:53Z
---

## Goal

No service can use up the machine area and crowd out the accounts' files.

The machine area is 128 MiB, encrypted, and shared: the accounts, the crash records, the paired Bluetooth devices, and soon the networks and the computer's own settings (T863, T896, T897) each keep a folder there. Nothing limits a folder today.

A limit of the file system's own for each folder, set where the area is opened, would hold for every service at once. systemd's own limit for a service's folder is not applied on btrfs.

## Done when

- [x] Each service's folder in the area has a limit, and the accounts' folder has room that no other can take
- [x] A test fills one folder to its limit, and an account is made and changed beside it
- [x] An area made by an earlier image gets the limits at its next start, with nothing lost

## Log

- 2026-12-24T08:25Z assigned: t916-limits
- 2026-12-24T08:25Z started
- 2026-12-24T08:46Z Mechanism: btrfs simple quotas, a level-1 group per folder, set by the area's script. Tried in a throwaway VM (Fedora kernel 7.3.10): 116 kill points and 16 power cuts in the upgrade with nothing lost.
  - The area holds about 32 MiB of files, not 128: btrfs keeps two copies of its own tables.
  - Pushed to base/machine-limits for one full run.
- 2026-12-24T08:48Z Run 51548739556 started on base/machine-limits (c723b835c7), full. Waiting for it.
- 2026-12-24T08:50Z The design and the code are read by the coordinator and accepted; it lands on its full run.
  - The file system's simple quotas are rated as sound by their own project, and in our kernel version a lost quota group is only logged, so it cannot stop the area.
  - Still wanted with the result: what the limits add to each start of the machine, measured, since the area is opened before anyone can sign in.
- 2026-12-24T09:49Z Run 51548739556 passed: 31 jobs green, none red, the skipped ones are those a branch never runs. SV13, SV14, SV8, SV11 and O1 passed in its reports.
  - Ready for the coordinator: base/machine-limits at c723b835c7. The branch's trigger line in base.yml comes out at the merge.
- 2026-12-24T09:49Z checked: Each service's folder in the area has a limit, and the accounts' folder has room that no other can take
- 2026-12-24T09:49Z checked: A test fills one folder to its limit, and an account is made and changed beside it
- 2026-12-24T09:49Z checked: An area made by an earlier image gets the limits at its next start, with nothing lost
- 2026-12-24T09:53Z done

## Result

Each folder of the machine area has a limit of its own, on main.
  - Full run 51548739556: 233 pass, 6 recorded, 0 fail; SV13 fills each folder and an account is made, renamed and changed beside it; SV14 converts an area of an earlier image, killed twice on the way, with nothing lost.
  - A start takes about 50 ms more in a virtual machine; it is read on the test PC with the next image.
