---
id: T195
title: A smaller initramfs: only what finds the disk
status: in-progress
owner: initramfs agent
area: os
created: 2026-12-18
updated: 2026-12-18T15:40Z
---

## Goal

From T096 (spec 24 section 12.11). The initramfs is 44.2 MB inside the signed kernel image, about twice the kernel, and most of it is not about finding the disk: network and Wi-Fi drivers with their firmware, file systems we do not boot from, LVM, RAID and LUKS, FIDO2 and PKCS#11, the hardware database, keymaps. Settled by the OS coordinator on 2026-12-18: cut those, and keep every driver for a disk or its controller that dracut puts in today (MMC, SD, card readers, USB storage and Intel VMD included), because the image is one for all machines and a machine whose disk is not found does not start at all. Expected: about 20 MB less in every kernel update.

## Done when

- [x] The initramfs holds only what finds the disk and switches to it, with every disk and controller driver of today kept; its size before and after, per part
- [x] The image build fails if a driver for the test VM's or the lab desktop's disk is missing from the initramfs
- [ ] Boots in the VM tests on both architectures' images and, before landing, on the lab desktop
- [x] Start-up measured before and after; what is given up (a root on LVM, RAID or LUKS, a prompt in the initramfs, network boot) written in spec 24

## Log

- 2026-12-18T13:45Z assigned: initramfs agent
- 2026-12-18T13:45Z started
- 2026-12-18T13:49Z Baseline x86_64: lab image of main (rouge-lab:lab) UKI 65.8 MB = kernel 21.4 + initrd 44.2 MB (microcode 0.3, uncompressed firmware cpio 8.9, zstd 35.1 MB holding 123 MB, 1435 files). Kernel modules per directory and file list kept under build/initramfs/before-x86. Most disk drivers (ahci, sd_mod, xhci, usb-storage, uas, virtio_blk) are built into our kernel; as modules today: nvme, vmd, mmc/sdhci and card readers, vmw_pvscsi, xen-scsifront, pci-hyperv, firewire-sbp2, nvdimm pmem.
- 2026-12-18T13:49Z Finding: the TPM setup in the initrd (systemd-tpm2-setup-early) reads hwdb property TPM2_BROKEN_NVPCR (60-tpm2.hwdb, an STMicro firmware quirk; src/shared/tpm2-util.c). So the full hwdb goes but a hwdb built from 60-tpm2.hwdb alone stays. No other udev rule in the initrd that concerns disks reads hwdb.
- 2026-12-18T14:01Z Baseline aarch64 (product image of main eedc414, initramfs.img from rouge/initramfs.bst): 101.5 MB, of which 62.6 MB firmware, 55 MB of it Qualcomm DSP firmware that dracut's qcom-adsp and devicetree-firmware modules put in so that USB drives survive the ADSP's restart on sc8280xp and X1 laptops: kept, as a disk matter.
- 2026-12-18T14:01Z Local trial of the new dracut config inside the aarch64 image (OrbStack): 101.5 -> 87.1 MB (zstd part 38.0 -> 26.3 MB); every storage module kept, all module dependencies present. Found and fixed: the image has no hwdb.d sources (only hwdb.bin), so the TPM entries are our own copy, checked against the full hwdb's TPM2_ properties at build time.
- 2026-12-18T14:05Z Commit 325c557 on base/initramfs (signed): dracut config cut, 90rouge-tpm2-hwdb, guard os/tools/initramfs-check with lists os/files/bootc/initramfs-required-{x86_64,aarch64}, run in seal-image and the lint job. Local trial in the x86_64 lab image (emulated): 44.2 -> 23.8 MB, 40/40 storage modules, all dependencies present, every ELF's libraries present, reproducible. base run 50311364902 started.
- 2026-12-18T14:50Z base run 50311364902 green (325c557): every job passed (image both arches, lint both arches with the guard, integrity incl. S1, updates, accounts). Sealed TEST UKI 65.8 -> 45.4 MB (initrd 44.2 -> 23.8); aarch64 initramfs 101.5 -> 87.1 MB. S1 initrd 2.69-2.75 -> 2.53-2.62 s, switch-root 1.68-1.70 -> 1.62 s (steady boots). Spec 24 section 12.12 written (e8ca6a3). Started base run 50319489143 by hand with lab-disk=true so the lab image is built and pushed as rouge-lab:<commit> for the coordinator's lab boot. (Repaired a duplicated header block in this task file, which the tool refused to read.)
- 2026-12-18T14:50Z checked: The initramfs holds only what finds the disk and switches to it, with every disk and controller driver of today kept; its size before and after, per part
- 2026-12-18T14:50Z checked: The image build fails if a driver for the test VM's or the lab desktop's disk is missing from the initramfs
- 2026-12-18T14:50Z checked: Start-up measured before and after; what is given up (a root on LVM, RAID or LUKS, a prompt in the initramfs, network boot) written in spec 24
- 2026-12-18T15:36Z base run 50319489143 (e8ca6a3, started by hand with lab-disk=true) green, lab disk job included: the lab image is ghcr.io/rougeos/rouge-lab:e8ca6a3d8b59e7cfb849f33e9f2d673dde0a7d5c. The lab desktop boot is the coordinator's; the aarch64 image is checked by the guard and a dracut trial, not booted (CI boots x86_64 only). Report sent.
- 2026-12-18T15:39Z Read, checked on the lab desktop and merged into main by the coordinator (e9240cf7). Lab desktop (the branch's lab image, e8ca6a3): started from its NVMe disk at the first try; the UKI on the ESP is 45.4 MB against 65.8 MB; start-up unchanged beyond one boot's spread (initrd 1.068 s against 1.067 s, 14.07 s against 14.21 s in all); the initrd's PCR extensions and TPM set-up ran, no unit failed. So on this machine the gain is the size of a kernel update, not time. Seen on the way, both there before this change and not from it: the kernel has no UAS driver at all (USB disks use the plain usb-storage driver, slower on fast enclosures), to add with the next kernel configuration change; and the lab machine's TPM has no room left for NV indexes, so systemd's lowest-priority NvPCR (login) is not allocated there (a quirk of that machine, noted and left)
- 2026-12-18T15:39Z checked: The initramfs holds only what finds the disk and switches to it, with every disk and controller driver of today kept; its size before and after, per part
- 2026-12-18T15:39Z checked: The image build fails if a driver for the test VM's or the lab desktop's disk is missing from the initramfs
- 2026-12-18T15:39Z checked: Start-up measured before and after; what is given up (a root on LVM, RAID or LUKS, a prompt in the initramfs, network boot) written in spec 24
- 2026-12-18T15:40Z Correction by the coordinator: the third item was ticked by mistake and is open again. The x86_64 image boots in the VM tests and on the lab desktop; no aarch64 image boots in CI, so the aarch64 initramfs is proven by the guard and a dracut trial only. To close it: one boot of main's aarch64 image under QEMU on the Mac
