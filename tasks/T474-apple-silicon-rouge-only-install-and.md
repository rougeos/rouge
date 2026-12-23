---
id: T474
title: Apple Silicon Rouge-only install and standalone firmware updates (no dual-boot macOS required)
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-22
updated: 2026-12-23T16:04Z
---

## Goal

Owner direction (2026-12-22): "Ok, that's fine for now. But at some point I'll want us to support rouge-only installs + updates over time."

Design and build a Rouge-only Apple Silicon install and firmware update flow (alongside Q300 and Q114) so a Mac can run Rouge without keeping a full macOS installation, while still receiving updated Broadcom Wi-Fi/Bluetooth firmware (via on-device HTTP Range fetch of Apple's Recovery/BaseSystem DMG into SEP-authenticated machine storage, never redistributing vendor binaries) and keeping Apple's required boot/coprocessor firmware updated.

## Done when

- [ ] Design Rouge-only Apple Silicon partition layout (minimal required Apple boot/Recovery containers + Rouge) and standalone on-device firmware update flow integrated with Q300/Q114
- [ ] Verify a Rouge-only install boots cleanly with Wi-Fi, Bluetooth, and Touch ID without a full macOS partition and can refresh radio firmware on-device

## Log

- 2026-12-23T16:04Z Drafted the Rouge-only Apple Silicon install and standalone firmware update plan:
  - The machine keeps what it needs to go back to macOS without a second computer (about 8 GiB instead of 40 to 60 GiB for a full dual-boot install), giving the rest of the disk to Rouge.
  - Per-machine radio, camera tuning, and install-time light-sensor calibration data live in the machine's encrypted area with versioned rollback, aligning with Q300 and Q114.
  - Routine radio and camera tuning refreshes run through a separate on-device updater, keeping boot-time extraction offline.
