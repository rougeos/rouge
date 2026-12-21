---
id: T096
title: Faster start-up: the TPM setup units, two units with a fixed second, the initramfs
status: done
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-18T12:29Z
---

## Goal

From the first weekly performance review (T092). Start-up after the kernel takes 2.9 s on the lab desktop and 4.7 s in the test VM.

Found:
- systemd-tpm2-setup and its early part take about 1.25 s on the lab desktop to create a TPM key that nothing of ours uses (the machine area and the machine ID make their own);
- systemd-boot-update and systemd-boot-random-seed each take about 1.0 s on every start, on every machine, which looks like a fixed delay and not work;
- switching from the initramfs takes 1.7 s. Also from the review, to decide and not to cut blindly:
  - a smaller initramfs holding only what is needed to find the disk (about 25 to 30 MB less in every update, since the signed kernel image is most of an update),
  - and what the image starts or ships that a desktop does not use (the printing stack, about 180 MB, is a product question for the owner; podman-remote, 40 MB).

## Done when

- [x] The cause of the fixed second in the two boot units found, and removed or moved after login
- [x] The TPM setup units checked against the boot integrity design (spec 21, Q131) and turned off if nothing needs them
- [x] A decision on the initramfs's contents, with the risk stated
- [x] Start-up measured before and after on the lab desktop and in the VM test

## Log

- 2026-12-18T09:10Z started
- 2026-12-18T09:14Z Branch base/startup (worktree build/worktrees/startup). Read systemd 261.5 source: /boot is the ESP as a gpt-auto automount;
  - systemd-boot-update, systemd-boot-random-seed and systemd-tpm2-setup (its NvPCR anchor secret is copied to the ESP) all finish right after the ESP is mounted, in S1's serial log of base run 50254138052.
  - S1 now records the units' timestamps, the ESP mount's journal, and a re-run of each step on the running system; dispatched integrity run 50264150468 (B0,S1) against main's images of base 50254138052.
- 2026-12-18T09:32Z Measured (integrity run 50264150468, S1 against main's images): the 1 s is not the units' work. bootctl's automount request for /boot comes at 6.580 s, the ESP's fsck ends at 6.645 s, but PID 1 starts mounting the ESP only at 7.510 s;
  - all three units (boot-update, boot-random-seed, and tpm2-setup, which copies its NvPCR anchor credential to /boot/loader/credentials) finish within 50 ms of the mount (7.53 to 7.57 s).
  - Run by hand on the running system: each bootctl call takes 22 to 28 ms with the ESP unmounted (5 ms mounted), and systemd-tpm2-setup 589 ms (its anchor sealing; SRK already present).
  - Second run 50267047943 records the device units and the whole journal between the request and the mount, to find what the mount job waits for.
  - Switch from the initramfs: 'Switching root' 3.959 s to the new manager's first job 5.499 s.
- 2026-12-18T09:48Z Cause found (integrity run 50267047943 and systemd 261.5's source): PID 1 rate-limits its /proc/self/mountinfo monitor (5 dispatches a second, src/core/mount.c) and, while limited, holds back every mount start job (src/core/unit.c, unit_start returns -EAGAIN).
  - The boot's early mounts hit it, so the ESP's mount job, requested at 6.760 s with its fsck done at 6.900 s, started at 7.600 s, when the window ended; nothing else in the journal in between.
  - Change (commit a7d2e9dd): ManagerEnvironment=SYSTEMD_DEFAULT_MOUNT_RATE_LIMIT_BURST=100 in /usr/lib/systemd/system.conf.d (the override systemd documents for this case), and systemd-tpm2-setup.service (main system) given a never-met condition:
  - it only stores the SRK public key and the NvPCR anchor in the in-memory /var and the anchor on the ESP, which nothing of ours reads;
  - the initrd's systemd-tpm2-setup-early stays (it makes the SRK and initializes the NvPCRs, Q131 (b)). Base run 50269697812 started (base.yml now runs on base/startup).
- 2026-12-18T10:43Z Base run 50269697812 (a7d2e9dd), S1 in the VM, four boots: userspace 3.647/3.400/3.196/3.346 s against 4.404/4.104/4.112/4.093 s on main (base 50254138052);
  - systemd-boot-update 0.20-0.27 s and systemd-boot-random-seed 0.21-0.25 s (were 0.96-1.00 and 0.91-0.95 s); systemd-tpm2-setup skipped (was 0.94-0.99 s);
  - the ESP mounts 2 ms after its fsck; sysinit.target at 2.71 s, critical chain now through rouge-machine-area.
  - Every other test of the run passed (tamper, graphics, memory, accounts short and O, updates MS and F); S1 and P0 failed only on the new banner check (see T076).
  - Initramfs measured from the lab image's UKI: 44.2 MB (0.3 microcode, 8.8 firmware stored plain, 35.1 zstd of 123 MB); a find-the-disk set estimated at about 22.7 MB.
  - Spec 24 section 12.11 written on the branch. Run 50278627176 started with the banner fix.
- 2026-12-18T10:46Z Initramfs proposal (for the coordinator, not built): (1) today 44.2 MB in the UKI; a find-the-disk set is about 22.7 MB, so about 21.5 MB less in every kernel update.
  - (2) How: dracut configuration only (dracut-rouge.conf): omit lvm, mdraid, crypt, systemd-cryptsetup, fido2, pkcs11, nvdimm, virtfs, virtiofs, qemu-net, hwdb, i18n, lunmask;
  - drop file systems other than btrfs, erofs, overlay; drop drivers/net and the firmware it brings.
  - Keep nvme, ahci, virtio_blk and virtio_scsi, vmd, usb-storage and uas, xhci, the TPM drivers, resume, and mmc on aarch64.
  - (3) What could break: disks behind Intel VMD or in RST RAID mode, roots on USB, SD or eMMC, a future encrypted root or any initrd prompt (keyboards and keymaps would have to come back), hibernation if resume were dropped, and storage hardware we have not listed.
  - (4) Lean: do it, with storage drivers kept by an explicit list, a check in the image build that the VM's and the lab desktop's storage drivers are in the initramfs, and a boot of the lab desktop before landing.
  - (5) Its effect on start-up (firmware hashing and loading 21 MB less, the kernel unpacking 60 MB less) is not measured.
- 2026-12-18T11:32Z Base run 50278627176 (8963d1a6): every job passed (integrity, accounts short and O, updates MS and F).
  - S1 userspace 5.154 (first boot: initrd-switch-root 2.27 s, machine area 1.22 s, both untouched by this work), 3.500, 3.548, 3.598 s;
  - boot-update 0.21-0.27 s, boot-random-seed 0.14-0.26 s, tpm2-setup skipped. Not done: the lab desktop's before and after (the coordinator's), and the initramfs decision (proposal logged above).
  - Ready for review on base/startup; not marked done.
- 2026-12-18T11:32Z checked: The cause of the fixed second in the two boot units found, and removed or moved after login
- 2026-12-18T11:33Z Merged into main by the coordinator (da630779) after reading the diff and the branch's run (50278627176, green in every job).
  - Cause of the fixed second: PID 1 handled at most 5 mount-table events a second and held every mount back meanwhile, so the ESP's mount waited;
  - the limit is 100 now (ManagerEnvironment in system.conf.d). The main system's half of systemd's TPM setup no longer runs (nothing reads its output); the initrd's half stays, with Q131.
  - In the VM: userspace 3.2 to 3.65 s against 4.1 to 4.4 s; the two boot units 0.14 to 0.27 s against 0.91 to 1.0 s.
  - The initramfs: settled by the coordinator in spec 24 section 12.11 (cut what is not about finding the disk, keep every disk and controller driver dracut puts in today), as a task of its own.
  - Left here: the measurement on the lab machine, once main's run has published the lab image. Branch, cache entries and worktree deleted
- 2026-12-18T11:33Z checked: The cause of the fixed second in the two boot units found, and removed or moved after login
- 2026-12-18T11:33Z checked: The TPM setup units checked against the boot integrity design (spec 21, Q131) and turned off if nothing needs them
- 2026-12-18T11:33Z checked: A decision on the initramfs's contents, with the risk stated
- 2026-12-18T12:29Z Measured on the lab machine by the coordinator, lab image from main's run on the merge (50286615787, green in every job):
  - start-up after the kernel 2.05 s and 2.14 s over two boots, against 2.84 s before (whole start 14.2 to 14.3 s against 15.3 s, of which 9.5 s is the firmware). systemd-boot-update 50 ms (was 462),
  - systemd-boot-random-seed 41 to 43 ms (was 453), systemd-tpm2-setup not run (was 717 ms), its initrd half 370 to 390 ms as before;
  - the machine area 1.24 s on the first boot after the update and 0.24 s on the next; the TPM's NV index count unchanged at 50;
  - 0 failed units. Results in build/lab/results/startup-20261218 (not tracked)
- 2026-12-18T12:29Z checked: Start-up measured before and after on the lab desktop and in the VM test
- 2026-12-18T12:29Z done
