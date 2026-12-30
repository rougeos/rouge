---
id: T2493
title: Start-up: the list shows a Windows that is on another disk
status: done
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-29T18:24Z
parent: T2351
---

## Goal

The list at the start shows a Windows on another disk of the computer too, and starts it.

D463 says so. Our boot loader finds a Windows by itself only on the partition that it was started from, so a Windows on another disk needs a way of its own, by the computer's own list of what it can start.

Until then the installer says that such a Windows is started from the computer's own menu.

## Done when

- [x] The list shows a Windows on another disk, and it starts from there
- [x] A disk that is not attached leaves no dead row in the list

## Log

- 2026-12-29T12:21Z started
- 2026-12-29T12:32Z The loader now lists a Windows on another disk by the firmware's own list and starts it by way of the firmware; nothing is written to that disk. On a work branch.
- 2026-12-29T12:32Z Virtual machine with two disks and stand-ins for Windows: 12 of 12 right; 6 rows fail without the change (run 52520351134). Not tried: a real Windows, Secure Boot, arm64, a full image.
- 2026-12-29T12:33Z It works in a virtual machine with two disks. At each start the list asks the computer which systems it knows, and shows a Windows on another disk if that disk is there. Choosing it restarts once and starts Windows the way the computer itself would, so its encryption should not ask for a recovery key.
  - Take the disk out, and the row is gone. Nothing is written on it.
  - Not tried yet: a real Windows, and real hardware. It goes with image 28, after two small finishing points.
- 2026-12-29T12:43Z A second Windows as the default is treated as the first; the two-disk test now runs in every full run with the image's loader. Trial run 52522650176 passed; the full-run step itself has not run yet.
- 2026-12-29T12:45Z Both finishing points are done and read: our update programs know a second Windows too, and the test with two disks now runs in every full round, in about a minute. It goes with image 28.
- 2026-12-29T18:24Z checked: The list shows a Windows on another disk, and it starts from there
- 2026-12-29T18:24Z checked: A disk that is not attached leaves no dead row in the list
- 2026-12-29T18:24Z Shown with stand-ins in a virtual machine: a Windows on another disk is listed and starts, and its row goes with the disk. A real Windows is tried with the start-up keys (T2625), with a person beside it.
- 2026-12-29T18:24Z done
