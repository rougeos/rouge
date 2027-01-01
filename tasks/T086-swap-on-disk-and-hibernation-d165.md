---
id: T086
title: Swap on disk and hibernation (D165)
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-17
updated: 2026-12-30T05:01Z
blocked: The computer keeps answering when its memory is full (T1520, done). Next is the memory guard's pausing (T1542), then swap on disk. The room for it is decided and in the installer.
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

## Choice

How much of the disk may Rouge set aside for swap?

It is decided when Rouge is installed and is hard to change later. Hibernation will need it too. A person doesn't see that space as free.

On a 256 GB disk, a computer with 16 GB of memory gives up 16 GB of it.

I recommend the first: it leaves room for hibernation, which you asked for. Swap itself is not switched on yet: a trial showed that the computer can still stop answering for some seconds when memory is full, and that has to be solved first.

1. As much as the computer's memory, between 8 and 32 GB; nothing on disks under 128 GB (Recommended)
2. Half the memory, at most 16 GB; hibernation would often not fit
3. Nothing: compressed memory only, as today, and no hibernation

Lean: 1

## Answer

- 2026-12-26T11:29Z option 1: As much as the computer's memory, between 8 and 32 GB; nothing on disks under 128 GB (Recommended)

## Done when

- [x] The state of the upstream work on hibernation under lockdown checked again, with the options and a recommendation put to the owner
- [x] A design for encrypted swap on disk and for the hibernation image: keys, TPM policy, place and size in the disk layout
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
- 2026-12-25T09:42Z The trial is finished: swap on an encrypted disk of its own behind a compressed cache, 8 GB of memory, three cases, three runs each with the guard on, off, and with an earlier reserve.
  - Without the guard, the program that takes all memory was ended in every run. With it, it lived through the window and the password check in 10 of 12 runs of the two smaller cases, and in none of the largest one, where the swap itself was full.
  - The person's session still went silent for more than 2 seconds in 11 of 27 runs, for some minutes at worst. So swap on disk alone does not keep a computer answering (T1520).
  - The guard's rule has to be written anew for it: it counts free memory only, and would pause far too early.
  - So it is not built yet. The room for it is another matter, since it can only be set aside at the installation: that goes to the owner now.
- 2026-12-25T09:42Z asked: How much of the disk may Rouge set aside for swap? It is decided when Rouge is installed and is hard to change later. Hibernation will need it too. A person doesn't see that space as free. On a 256 GB disk, a computer with 16 GB of memory gives up 16 GB of it. I recommend the first: it leaves room for hibernation, which you asked for. Swap itself is not switched on yet: a trial showed that the computer can still stop answering for some seconds when memory is full, and that has to be solved first. (1: As much as the computer's memory, between 8 and 32 GB; nothing on disks under 128 GB (Recommended); 2: Half the memory, at most 16 GB; hibernation would often not fit; 3: Nothing: compressed memory only, as today, and no hibernation)
- 2026-12-25T09:42Z Correction to the entry before: the session went silent for more than 2 seconds in 12 of 27 runs, not 11.
- 2026-12-25T20:09Z The installer's first stage (T1559) can make a swap partition when asked, last on the disk, with a type of our own: BC2FDF53-86F8-4C70-8013-660B36E36A98. Confirmed by the OS coordinator as the type for our swap. Its size stays none until the owner's answer.
- 2026-12-26T11:29Z answered: option 1 (As much as the computer's memory, between 8 and 32 GB; nothing on disks under 128 GB (Recommended))
- 2026-12-26T11:30Z checked: The state of the upstream work on hibernation under lockdown checked again, with the options and a recommendation put to the owner
- 2026-12-26T11:30Z checked: A design for encrypted swap on disk and for the hibernation image: keys, TPM policy, place and size in the disk layout
- 2026-12-26T11:30Z blocked: The computer must keep answering when its memory is full before swap is switched on (T1520). The room for it is decided and goes into the installer.
- 2026-12-26T11:30Z The owner's answer is D426: as much as the computer's memory, between 8 and 32 GB, and nothing on disks under 128 GB.
  - The installer makes the partition from now on, and leaves it empty (T1559).
  - Swap itself stays off until the computer keeps answering when its memory is full (T1520).
  - Hibernation waits for Linux. It is looked at again with each new kernel.
- 2026-12-26T22:48Z To hold when swap on the disk comes: the setup of a new computer has the person's password and recovery key in memory for some minutes. Its unit's memory must stay out of the swap on the disk, as the sign-in's does.
- 2026-12-28T11:19Z blocked: The computer keeps answering when its memory is full (T1520, done). Next is the memory guard's pausing (T1542), then swap on disk. The room for it is decided and in the installer.
- 2026-12-30T00:15Z The memory guard's pausing is finished (T1542, image 31), so the two halves go on now, each with an agent.
  - Swap on disk, encrypted with a new key at each start, as designed on 25 December.
  - Hibernation: where the work on it in Linux stands today, and what the owner has to choose (Q115).
  - The Mac's side looks at whether its drivers bear it.
- 2026-12-30T00:18Z started
- 2026-12-30T00:18Z Swap on disk, first piece, on branch base/disk-swap: the mechanism behind a switch that is off; its tests and trials in a virtual machine are next.
- 2026-12-30T00:25Z Hibernation: where Linux stands was read again today. Nothing is merged; two proposals are open, neither ready. The page is in spec 22, section 5.1, with the ways and a recommendation. Not pushed yet.
- 2026-12-30T01:18Z Swap on disk, off by default: built and tried in a virtual machine (branch base/disk-swap). Swap on our own partition is encrypted, what is written is not readable there, and without the partition the computer has compressed memory as before. Test M2 passes; the same test fails without the change. A measurement under full memory is running.
- 2026-12-30T01:55Z Measured in a virtual machine while a program takes all memory, three runs each, longest silence of a stand-in session. With swap on disk: 0.7 to 2.4 s at 4 GB, 0.3 to 2.8 s at 2 GB. With compressed memory only: under 0.1 s at both, and the program is stopped with much less taken. Swap on disk stays switched off.
- 2026-12-30T01:56Z Coordinator: read whole. Encrypted swap on the disk is built and works in a virtual machine; it stays switched off.
  - Measured with the memory full: more programs fit (about 9.8 GiB against 5.3 on a 4 GB computer), but the session was silent for up to 2.4 s there and 2.8 s with 2 GB, against under 0.1 s with today's compressed memory.
  - One more measurement, with apps being paused as the desktop does it, says whether it is worth trying on real disks.
  - Two small repairs are asked for.
- 2026-12-30T03:14Z Swap on disk, still switched off: the key can no longer be read back, and a partition that holds anything is left alone. In a virtual machine with 4 GB and pausing on, the session was not held up before or after the pause, with swap on disk or compressed memory only. A trial on real disks is what comes next.
- 2026-12-30T03:14Z Swap on the disk is built and stays switched off. Its test passes in all 12 rows.
  - With apps paused in time, the longest silence at 4 GB was under 0.03 s, with the disk as with compressed memory. Before, without pausing, it was up to 2.4 s.
  - But apps are paused earlier than today: at about 2.7 GiB taken instead of 3.4. The limit that does this was chosen, not measured. It is looked at before a trial on a real disk, since more room is the point of the change.
  - Two outside readings are going.
- 2026-12-30T03:24Z Both outside readings are in. The way it starts is made simpler: compressed memory comes up as today, and the disk takes over after that, from a service that no start waits for. The point at which apps are paused is worked on in the same step.
- 2026-12-30T05:00Z Review points repaired on base/disk-swap (85ed6c4d19), switch still off: swap on the disk is its own service after zram, undone whole if it fails or is killed.
  - Hosted trials (not a base run): M2 17 rows pass, guard tests 92 pass, check-sources 48 passed.
  - 4 GB virtual machine, 3 runs each: apps paused at 3.4 to 3.5 GiB taken with disk swap as with zram; longest silence 0.05 s.
- 2026-12-30T05:01Z assigned: os-coordinator
- 2026-12-30T05:01Z The points of both readings are repaired, on a branch, with the switch still off. 17 rows of tests pass in virtual machines.
  - Measured with 4 GB of memory, three times each: swap on the disk stops the biggest program at the same moment as compressed memory does today, after about 3.5 s, and nothing stands still. It gives no more room before that stop.
  - So swap on the disk is worth switching on only together with hibernation, which needs the same space. It waits for that trial (T2713).
  - Not tried: a real disk, aarch64, a suspended computer.
