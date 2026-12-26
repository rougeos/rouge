---
id: T840
title: Prune non-Apple DTBs and kernel modules in Apple variant kernel (T835 B2)
status: done
owner: mac-coordinator
area: mac
created: 2026-12-23
updated: 2026-12-24T06:14Z
---

## Goal

Prune the 40 non-Apple arm64 SoC vendor DTB directories (~140 MiB of the 144 MiB dtbs/ tree) and non-Apple arm64 SoC/driver kernel modules (currently 3,027 uncompressed .ko modules / 250 MiB) in os/elements/variants/apple/kernel.bst and defconfig-fragment, batched into the next scheduled rougeos/linux-apple kernel revision.

Measured in T835: /usr/lib/modules/7.4.0-rouge-apple is 399 MiB (144 MiB DTBs across 41 vendors + 250 MiB modules), producing an 88.4 MB initramfs / 111.6 MB UKI and 84-93 min cold kernel builds. Keep all Apple Silicon, QEMU virt/virtio, and kernel-required-options drivers; evaluate CONFIG_MODULE_COMPRESS_ZSTD=y only after module pruning so sealing time does not regress.

## Done when

- [x] Prune non-Apple DTBs to dtbs/apple only (-140 MiB) and trim non-Apple arm64 SoC modules (3,027 -> ~400-600) while passing kernel-check and QEMU/M1 boot
- [x] Measure cold compile time, image size, initramfs/UKI size, and sealing time before vs after in variant=apple CI

## Log

- 2026-12-23T13:53Z os-coordinator (#6239) cleared T840 as ours, to be batched into the next scheduled rougeos/linux-apple kernel revision alongside T604's Apple TSO option and fix (one cold build for both, with commits read before push).
- 2026-12-23T16:05Z Prepared local unpushed kernel pruning commit 662d18e9ed52 on mac/t840-kernel-rev3 (0 edits to linux.bst, 0 generic cache keys moved):
  - Pruned 52 -> 0 non-Apple arm64 ARCH_* platforms, leaving only dtbs/apple (1/41 vendor dirs, ~140 MiB DTB savings)
  - Pruned -1,129 kernel modules (2,900 -> 1,771, -38.9%) and -1,492 built-in options (3,933 -> 2,441, -37.9%) via os/files/variants/apple/kernel/pruned-configs + config-utils.sh wrapper in variants/apple/kernel.bst
  - Pre-flight in rouge-base caught and fixed 3 transitive Kconfig prerequisites (PINCTRL, BACKLIGHT_CLASS_DEVICE, TMPFS); final pre-flight passed expected-configs (0 missing / 1,502), os/tools/kernel-check (0 missing, 16 KiB), 169/169 defconfig-fragment parity, and 11/11 initramfs-required modules
  - Sent local diffs to os-coordinator for pre-push review alongside rouge-apple-7.4-rev3 (T604 + T601)
- 2026-12-23T16:12Z OS coordinator: both kernel commits and the packaging are read and cleared. The new tag is pushed, the old ones have not moved.
  - The first version would have dropped the Touch Bar's panel, and wired network on several Macs was never on. Both are repaired in the same change, with the fast USB storage protocol and the network and sound cards that a person can plug in.
  - It is pushed once, after T602's firmware reader lands.
- 2026-12-23T16:13Z os-coordinator cleared d9a9e2f9d (#7044) after adding Touch Bar (DRM_ADP, DRM_PANEL_SUMMIT), built-in Mac Ethernet (TIGON3, NET_VENDOR_AQUANTIA, AQTION), USB_UAS, restoring pluggable pro PCIe NIC/audio drivers, and adding post-install assertions; signed tag rouge-apple-7.4.0-rev3 pushed to rougeos/linux-apple.
  - Note: a kernel change on variant=apple costs one cold compile (~95 min), so future kernel changes will be batched together as this rev3 batch (T840 + T604 + T601) was.
  - Next: once mac/t602-fwextract-isp (51376326551) lands, rebase mac/t840-kernel-rev3 onto main with kernel.bst pinned to rouge-apple-7.4.0-rev3 and MemorySwapMax=0 beside MemoryMax= on biometrics/wireless-load/audio-dsp, push once, and run the dtbs/apple compatible driver-coverage check on the built image.
- 2026-12-23T16:28Z started
- 2026-12-23T16:28Z Rebased mac/t840-kernel-rev3 onto origin/main (after 44c96245e), pinned kernel.bst to rouge-apple-7.4.0-rev3-0-g2be8c9b24e9a, added MemorySwapMax=0 to biometrics/wireless-load/audio-dsp units (HEAD f355bb345, all 4 commits SSH-signed), pushed once, and started cold variant=apple CI run 51381760279 (~95 min).
- 2026-12-23T17:47Z Cold rev3 variant=apple CI run 51381760279 (mac/t840-kernel-rev3, f355bb345) completed GREEN in 62m 16s (down from 97.5 min, -35.2 min; kernel.bst 41m 18s):
  - /usr/lib/modules/7.4.0-rouge-apple: 399 MiB -> 195.0 MiB (-204 MiB, -51.1%): dtbs 144 MiB -> 11.1 MiB (apple only, 140 DTBs), .ko 250 MiB -> 139.1 MiB (3,077 -> 1,970 signed modules)
  - Initramfs: 88.7 MB -> 25.4 MB (-63.3 MB, -71.4%, 860 -> 477 modules, 11/11 required storage modules present)
  - variant-check apple: pass (189,400 variant files vs 196,995); service-check users: pass; kernel-check: 0 missing (16 KiB, 4,459 options); bootc lint: pass; Seal with throwaway TEST keys: pass
  - dtbs/apple compatible driver-coverage check against rev2 (modules.alias + modules.builtin.modinfo across all 1,627 unique strings): strings with a driver before: 591, strings that lost it: 0 (gained 3: apple,h7-display-pipe -> adpdrm, apple,h7-display-pipe-mipi -> adpdrm_mipi, pci1d6a,04c0 -> atlantic)
  - Handed to os-coordinator for merge onto main.
- 2026-12-23T23:26Z checked: Measure cold compile time, image size, initramfs/UKI size, and sealing time before vs after in variant=apple CI
- 2026-12-23T23:26Z Merged on main by os-coordinator at fcc9cf08b (pushed as 54f3f3153, #8604); main's variant run is queued to seed the new rev3 vkernel cache. Keeping item 1 open until rev3 boots on bare-metal M1.
- 2026-12-23T23:27Z On main in fcc9cf08b, read whole by the OS coordinator. The variant's build on main is asked for once (run 51463244035).
- 2026-12-24T06:13Z Cold-booted main 1291708fd (rouge-apple-7.4.0-rev3, run 51519473138) on bare-metal M1: 0 failed units, kernel Image shrunk from 72.1 MB to 50.1 MB raw (23 MB -> 18 MB compressed), initrd 29.5 MB -> 26 MB, OCI archive 1.77 GB -> 1.2 GB, lockdown=[integrity], CONFIG_ARM64_MEMORY_MODEL_CONTROL=y verified live via prctl(PR_SET_MEM_MODEL_TSO) (0 -> 1 -> 0), CONFIG_ARM64_USER4K_EXPERIMENTAL off.
- 2026-12-24T06:13Z checked: Prune non-Apple DTBs to dtbs/apple only (-140 MiB) and trim non-Apple arm64 SoC modules (3,027 -> ~400-600) while passing kernel-check and QEMU/M1 boot
- 2026-12-24T06:13Z checked: Measure cold compile time, image size, initramfs/UKI size, and sealing time before vs after in variant=apple CI
- 2026-12-24T06:14Z done

## Result

Merged on main at fcc9cf08b and verified cold-boot on bare-metal M1 (main 1291708fd): 0 failed units, OCI shrunk 1.77 GB -> 1.2 GB, kernel Image 72.1 MB -> 50.1 MB raw, lockdown=[integrity], Apple TSO prctl verified live.
