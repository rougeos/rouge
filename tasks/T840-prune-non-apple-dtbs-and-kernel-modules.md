---
id: T840
title: Prune non-Apple DTBs and kernel modules in Apple variant kernel (T835 B2)
status: queued
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-23T13:53Z
---

## Goal

Prune the 40 non-Apple arm64 SoC vendor DTB directories (~140 MiB of the 144 MiB dtbs/ tree) and non-Apple arm64 SoC/driver kernel modules (currently 3,027 uncompressed .ko modules / 250 MiB) in os/elements/variants/apple/kernel.bst and defconfig-fragment, batched into the next scheduled rougeos/linux-apple kernel revision.

Measured in T835: /usr/lib/modules/7.4.0-rouge-apple is 399 MiB (144 MiB DTBs across 41 vendors + 250 MiB modules), producing an 88.4 MB initramfs / 111.6 MB UKI and 84-93 min cold kernel builds. Keep all Apple Silicon, QEMU virt/virtio, and kernel-required-options drivers; evaluate CONFIG_MODULE_COMPRESS_ZSTD=y only after module pruning so sealing time does not regress.

## Done when

- [ ] Prune non-Apple DTBs to dtbs/apple only (-140 MiB) and trim non-Apple arm64 SoC modules (3,027 -> ~400-600) while passing kernel-check and QEMU/M1 boot
- [ ] Measure cold compile time, image size, initramfs/UKI size, and sealing time before vs after in variant=apple CI

## Log

- 2026-12-23T13:53Z os-coordinator (#6239) cleared T840 as ours, to be batched into the next scheduled rougeos/linux-apple kernel revision alongside T604's Apple TSO option and fix (one cold build for both, with commits read before push).
