---
id: T2580
title: External disks — Report failed writes and removal through system notifications
status: in-progress
owner: t2580-disk-notices
area: kit
created: 2026-12-29
updated: 2026-12-29T10:43Z
parent: T2031
---

## Goal

The owner approved the Files sidebar and wants warnings in the notification system (T2032). A disk that vanishes while closing loses its row. Files cannot reliably warn about missing changes in that row. T111 handles a busy disk. T1832 covers app notices through the portal.

Use the desktop’s own disk state or give Files a supported way to send and withdraw a system notice. For example, unplug a test drive while writing. If vanished.wasWriting is yes or notKnown, issue one warning even with two Files windows. Check an eject failure after sleep as well.

A delayed success must never tell someone to unplug a disk that has reopened. See the external disks section of specs/16-files-app.md for the exact eject number and canBeTakenOut checks.

## Done when

- [x] Tell Apps which interface or desktop change covers disk notices. Keep the desktop’s busy dialog separate.
- [ ] On Linux exercise a failed write, removal with an uncertain write and a later reopening. No duplicate warning or stale removal advice.

## Log

- 2026-12-29T09:59Z The desktop shows these notices itself, once for all Files windows, beside its own four (T1781). Files sends nothing.
  - It reads the disks service: a disk that vanished while something was written or may have been, and a write or an eject that failed. Nothing in a notice says that a disk may be unplugged.
  - It comes after the 71st build and the move out of kit/ (T2570). The Files sidebar does not wait for it.
- 2026-12-29T10:00Z checked: Tell Apps which interface or desktop change covers disk notices. Keep the desktop’s busy dialog separate.
- 2026-12-29T10:00Z Agreed with Apps: the wording is written and read on the desktop's side.
  - Say that the latest changes may be missing where that is not certain.
  - After sleep, suggest to open the drive and eject it again, if it is still connected.
  - Only the row of a connected drive in Files says that it is safe to unplug, after a fresh question to the service.
- 2026-12-29T10:36Z assigned: t2580-disk-notices
- 2026-12-29T10:38Z started
- 2026-12-29T10:43Z Code on kit/t2580-disk-notices (ef67f2e538): the desktop's notices of a failed write, a failed eject and a vanished disk; 49 node tests pass. Hosted jobs running: 52503491597 (arm64), 52503503573 (x86_64), 52503518577 (translations).
