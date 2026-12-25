---
id: T086
title: Swap on disk and hibernation (D165)
status: in-progress
owner: t086-swap
area: os
created: 2026-12-17
updated: 2026-12-25T08:11Z
---

## Goal

The owner, 2026-12-17, after being told the image has no swap and that the specs intended compressed memory only: "As long as we're tracking a task to have disk swap + hibernation that's fine. We'll need both."

(D165). So Rouge gets swap on disk and hibernation, in addition to compressed memory (T085, which goes first).

What stands in the way, from spec 22 section 5:
- a locked-down kernel refuses to hibernate, because the saved memory could be altered on disk and holds users' keys;
- released Linux has no encrypted, authenticated hibernation image, and two series that would add one are under review upstream.

Swap on disk would hold signed-in users' decrypted memory, so it must be encrypted; a swap file on our one btrfs partition needs its own subvolume with no copy-on-write, checksums, compression or snapshots.

Boot integrity (D102) is not to be weakened for this.

Open points are Q115 and Q162: which way to hibernation (carry an unmerged series in our kernel, or wait for upstream and prepare), how the swap and the hibernation image are encrypted and tied to the TPM, how much disk they take and where, and by when.

## Done when

- [ ] The state of the upstream work on hibernation under lockdown checked again, with the options and a recommendation put to the owner
- [ ] A design for encrypted swap on disk and for the hibernation image: keys, TPM policy, place and size in the disk layout
- [ ] Encrypted swap on disk works, with compressed memory in front of it, tested in every build
- [ ] A laptop hibernates and resumes with Secure Boot and lockdown on, and moves from sleep to hibernation before its battery runs out
- [ ] Specs 04, 21 and 22 say what was built

## Log

- 2026-12-25T05:24Z assigned: t086-swap
- 2026-12-25T05:24Z started
- 2026-12-25T05:24Z Reading done: specs, memory settings, space manager, kernel 7.4 source (zram, zswap, swap on btrfs). Now: the state of hibernation upstream, then small measurements.
- 2026-12-25T05:36Z Measured in the shared Linux machine (noisy, 1 and 9 processors): swap files of 1 to 16 GiB are made, switched on and off empty in under 30 ms each; dm-crypt's work queues cost about 0.1 ms per 4 KiB write on one processor. Own devices removed afterwards.
- 2026-12-25T05:38Z Design written (swap partition, key per start, zswap in front; hibernation: wait, reserve the room now) with three questions for the owner. Handed to the coordinator. Nothing built; T1520 with disk swap is not yet measured.
- 2026-12-25T05:38Z The design is read (items 1 and 2). It is not a decision yet: one trial comes first, then the question goes to the owner.
  - A partition of its own for swap, made at the installation, as large as the memory (8 to 32 GB). A swap file cannot be encrypted safely on our file system.
  - It is encrypted with a new key at each start that is never stored, so nothing on it can be read once the computer is off.
  - The compressed memory changes its form there (zswap instead of zram), because that one moves what does not compress to the disk by itself. Computers without the partition stay as they are.
  - Hibernation: no version of Linux can do it with Secure Boot on yet. Two proposals are being discussed. We wait, and the partition is what has to be chosen today so that nothing on the disk changes later.
  - The trial: whether this keeps a computer usable when its memory is full of data that does not compress (T1520).
- 2026-12-25T06:31Z The trial has started: swap on a disk of its own, encrypted, behind a compressed cache, without zram, on a virtual machine with 8 GB. Three cases, with the guard on and off, three times each.
  - The first run went well for the app: it was paused, lived through a window and a password check, and went on afterwards.
  - The computer was silent for about 6 seconds before the pause, which is too long; that is looked at with the other runs.
- 2026-12-25T08:11Z The trial's series is running, seen by the OS coordinator: one VM, the third repeat began at 08:10Z, and the last file was written a minute before. The agent reports when the series has ended.
