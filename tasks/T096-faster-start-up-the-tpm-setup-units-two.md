---
id: T096
title: Faster start-up: the TPM setup units, two units with a fixed second, the initramfs
status: in-progress
owner: os coordinator
area: os
created: 2026-12-17
updated: 2026-12-18T10:43Z
---

## Goal

From the first weekly performance review (T092). Start-up after the kernel takes 2.9 s on the lab desktop and 4.7 s in the test VM. Found: systemd-tpm2-setup and its early part take about 1.25 s on the lab desktop to create a TPM key that nothing of ours uses (the machine area and the machine ID make their own); systemd-boot-update and systemd-boot-random-seed each take about 1.0 s on every start, on every machine, which looks like a fixed delay and not work; switching from the initramfs takes 1.7 s. Also from the review, to decide and not to cut blindly: a smaller initramfs holding only what is needed to find the disk (about 25 to 30 MB less in every update, since the signed kernel image is most of an update), and what the image starts or ships that a desktop does not use (the printing stack, about 180 MB, is a product question for the owner; podman-remote, 40 MB).

## Done when

- [ ] The cause of the fixed second in the two boot units found, and removed or moved after login
- [ ] The TPM setup units checked against the boot integrity design (spec 21, Q131) and turned off if nothing needs them
- [ ] A decision on the initramfs's contents, with the risk stated
- [ ] Start-up measured before and after on the lab desktop and in the VM test

## Log

- 2026-12-18T09:10Z started
- 2026-12-18T09:14Z Branch base/startup (worktree build/worktrees/startup). Read systemd 261.5 source: /boot is the ESP as a gpt-auto automount; systemd-boot-update, systemd-boot-random-seed and systemd-tpm2-setup (its NvPCR anchor secret is copied to the ESP) all finish right after the ESP is mounted, in S1's serial log of base run 50254138052. S1 now records the units' timestamps, the ESP mount's journal, and a re-run of each step on the running system; dispatched integrity run 50264150468 (B0,S1) against main's images of base 50254138052.
- 2026-12-18T09:32Z Measured (integrity run 50264150468, S1 against main's images): the 1 s is not the units' work. bootctl's automount request for /boot comes at 6.580 s, the ESP's fsck ends at 6.645 s, but PID 1 starts mounting the ESP only at 7.510 s; all three units (boot-update, boot-random-seed, and tpm2-setup, which copies its NvPCR anchor credential to /boot/loader/credentials) finish within 50 ms of the mount (7.53 to 7.57 s). Run by hand on the running system: each bootctl call takes 22 to 28 ms with the ESP unmounted (5 ms mounted), and systemd-tpm2-setup 589 ms (its anchor sealing; SRK already present). Second run 50267047943 records the device units and the whole journal between the request and the mount, to find what the mount job waits for. Switch from the initramfs: 'Switching root' 3.959 s to the new manager's first job 5.499 s.
- 2026-12-18T09:48Z Cause found (integrity run 50267047943 and systemd 261.5's source): PID 1 rate-limits its /proc/self/mountinfo monitor (5 dispatches a second, src/core/mount.c) and, while limited, holds back every mount start job (src/core/unit.c, unit_start returns -EAGAIN). The boot's early mounts hit it, so the ESP's mount job, requested at 6.760 s with its fsck done at 6.900 s, started at 7.600 s, when the window ended; nothing else in the journal in between. Change (commit a7d2e9dd): ManagerEnvironment=SYSTEMD_DEFAULT_MOUNT_RATE_LIMIT_BURST=100 in /usr/lib/systemd/system.conf.d (the override systemd documents for this case), and systemd-tpm2-setup.service (main system) given a never-met condition: it only stores the SRK public key and the NvPCR anchor in the in-memory /var and the anchor on the ESP, which nothing of ours reads; the initrd's systemd-tpm2-setup-early stays (it makes the SRK and initializes the NvPCRs, Q131 (b)). Base run 50269697812 started (base.yml now runs on base/startup).
- 2026-12-18T10:43Z Base run 50269697812 (a7d2e9dd), S1 in the VM, four boots: userspace 3.647/3.400/3.196/3.346 s against 4.404/4.104/4.112/4.093 s on main (base 50254138052); systemd-boot-update 0.20-0.27 s and systemd-boot-random-seed 0.21-0.25 s (were 0.96-1.00 and 0.91-0.95 s); systemd-tpm2-setup skipped (was 0.94-0.99 s); the ESP mounts 2 ms after its fsck; sysinit.target at 2.71 s, critical chain now through rouge-machine-area. Every other test of the run passed (tamper, graphics, memory, accounts short and O, updates MS and F); S1 and P0 failed only on the new banner check (see T076). Initramfs measured from the lab image's UKI: 44.2 MB (0.3 microcode, 8.8 firmware stored plain, 35.1 zstd of 123 MB); a find-the-disk set estimated at about 22.7 MB. Spec 24 section 12.11 written on the branch. Run 50278627176 started with the banner fix.
