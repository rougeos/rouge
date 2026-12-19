# 36. Page sizes: our aarch64 image under a 16 KiB page kernel

**Status: investigation (task T211), 2026-12-18, and its result. The decision it led to is [D176](../decisions/D176-one-aarch64-image-4k-disk-formats.md): one aarch64 image, Apple Silicon a hardware variant, 4 KiB blocks in every file system we make. How to try another kernel: [os/docs/another-kernel.md](../os/docs/another-kernel.md).**

First step of brick 4 of [the OS plan](os-plan.md) (hardware variants).

## The answer in short

Yes. Our aarch64 TEST image, unchanged except for the kernel and its modules, starts and works under a kernel built with 16 KiB pages. It was tested under QEMU with Apple's hypervisor (HVF) on an Apple Silicon Mac. Nothing in our user space broke. Nothing needed to change for this to work; the changes listed at the end make the disk rules explicit.

The one aarch64 user space can serve both 4 KiB machines (QEMU, ARM PCs and boards) and 16 KiB machines (Apple Silicon). Only the kernel and its modules differ. So Apple Silicon is a hardware variant in the sense of spec 28: its own kernel element, everything else shared. It does not need a separate image line.

## Why 16 KiB matters

Apple Silicon Macs need a Linux kernel built with 16 KiB pages. Their IOMMUs (Apple's DART) work only with 16 KiB pages, and the Linux IOMMU code requires the IOMMU page to be no larger than the CPU page. The Asahi project says a 4 KiB kernel can boot on these machines only with "very hacky patches". In 2025 the Apple PCIe driver was made to depend on 16 KiB pages in the kernel's configuration. The processors themselves also support 4 KiB pages (for Rosetta), but the IOMMU does not.

Sources: Asahi Linux, "Broken software" (asahilinux.org/docs/sw/broken-software); the DART driver series on the kernel mailing list (2021); "PCI: apple: Add depends on PAGE_SIZE_16KB" (kernel mailing list, February 2025).

## What was run, and how it differs from a real build

1. **Image.** The `image-aarch64` artifact of base run 50328970116 (main at e9240cf7a1, green): `rouge-test-aarch64.oci.tar.zst` and `seal-tools-aarch64.tar.zst`.
2. **Kernel.** Linux 7.3.8 from kernel.org (its checksum matches kernel.org's published list), the same version as our kernel element. It was configured exactly as `os/elements/kernel/linux.bst` does it: `make defconfig`, freedesktop-sdk's own configuration scripts at the junction's tag (26.08.6), then our lines (module signing with an empty certificate slot, `MODULE_SIG_FORCE`, lockdown, the log size). One change was added: `ARM64_16K_PAGES` in place of `ARM64_4K_PAGES`. The relink kit was recorded and checked bit for bit, as the element does. Build: 49.5 minutes at low priority on 9 cores of the OrbStack machine, beside other work, through the shared lock.
3. **Disk.** The tool now in the tree as `os/tools/swap-kernel` (described below) put that kernel and its modules into the image, sealed it with our own `os/tools/seal-image` (throwaway TEST keys: certificate into the kernel's slot, every module signed, the initramfs made again by our dracut configuration, the UKI built and signed), and installed it with our own `os/tools/make-disk-subvol`.
4. **Start and checks.** QEMU 11.1 with HVF, `virt` machine, 4 GiB, a software TPM, Homebrew's edk2 firmware. Checks ran as commands on the serial console (the ones in the table below), then two parts of our accounts suite (`os/tests/accounts.py`, parts O and FP, short counts).
5. **Baseline.** The same tool was first run with the image's own 4 KiB kernel, and the same checks and suites were run on that disk, so every 16 KiB result has a 4 KiB result beside it.

What differs from a real build:

- The kernel was built with Fedora's toolchain (gcc 16.2.1, bindgen 0.72.1), not freedesktop-sdk's (gcc 16.2.0, bindgen 0.73.2). Apart from the version strings and the page size, the configuration differs from the image's only in options that follow from the page size (listed below) and in GCC plugin options that only exist with plugin headers (all of them off in our kernel anyway).
- The swapped image is flattened to one layer before sealing. Sealing rewrites the image layer by layer (spec 29), and that step does not handle files deleted in an upper layer. A test disk loses nothing by this; layers only matter to updates.
- Secure Boot is not checked: Homebrew's firmware has none. The UKI is signed, and the modules are signed and enforced (`module.sig_enforce=1`, `lockdown=integrity` were on).
- The TPM is a software TPM. Measured start-up worked as on 4 KiB.
- Nothing ran on Apple hardware outside a VM. The guest runs on an Apple Silicon processor, so the 16 KiB page granule is the real one. Apple's IOMMU, device tree and boot chain are not involved.
- No CI run was used (see "CI" below).

## Results by area

Each line gives the 16 KiB result. The 4 KiB baseline gave the same result everywhere unless the line says otherwise. The raw output (serial logs, command output, the suites' results) is kept outside the repository; what it showed is said in each line.

| Area | Result |
| --- | --- |
| Start-up | Works. `getconf PAGESIZE` gives 16384. Login on the console at 16 s. `systemctl is-system-running`: running, no failed unit. systemd-analyze: 11.5 s, against 17 s on 4 KiB (one run each; not a measurement). |
| UKI and initramfs | Works. The seal step's guard (every storage driver and every module dependency in the initramfs) passed. Nothing depends on the page size. The UKI has no device tree section: its sections are `.linux`, `.initrd`, `.cmdline`, `.osrel`, `.uname`, `.hwids`, `.sbat` (and the stub's own). |
| Root btrfs, 4 KiB sectors | Works through btrfs's subpage support. The root is 4 KiB sectors, 16 KiB nodes. 50 MB written plain and with zstd, read back the same after dropping caches; holes punched at 4 KiB and 16 KiB offsets; scrub of 4.6 GiB clean. |
| composefs, erofs, overlayfs | Works. The root is the composefs overlay with `verity=require` and `metacopy=on`. The erofs image has 4 KiB blocks, which the kernel accepts up to the page size. |
| fs-verity | Works. The composefs objects carry SHA-512 verity with 4 KiB Merkle blocks. Every file of `/usr` was read through the overlay with no error (13 s). New files on btrfs take verity at 4 KiB blocks. 16 KiB blocks are refused on both kernels, because a verity block may not be larger than the file system's block. |
| Machine area (TPM, dm-crypt over loop, btrfs) | Works. Sealed to the TPM at first start and opened. Its btrfs, made at first start under the 16 KiB kernel by the image's btrfs-progs 7.3, has 4 KiB sectors, so 4 KiB kernels can read it too. |
| Account folders (loop file, LUKS2 with 4096-byte sectors, btrfs, the 64 MiB steps, hole punching) | Works. Part O (the ordinary path, short counts): 27 pass, 1 recorded, 0 fail, 35 results with FP and none failed. On the 4 KiB baseline the same part had one failure, O29 (sign-in on a 1 TB partition, T188): its second sign-in was refused with "NoDiskSpace: 1 MiB of the folder ... are not set aside". It passed on 16 KiB. One run each, so this says nothing about page size; it is a fault to look at on its own (the test scripts were main's head, the image main at e9240cf7, which has T188's fix). The 64 MiB steps are multiples of 16 KiB, so no alignment changes. |
| Flatpak (the tests' own repository and apps) | Works. Part FP (F1 to F3, F5 to F8): 6 pass, 1 recorded, on both page sizes. |
| zram | Works. 3.9 GiB zstd device, swap at priority 100. Under 5 GiB of touched memory in a 4 GiB machine the kernel swapped 114,000 pages to it. Sizes are computed in MiB from MemTotal, not from pages. |
| podman | Works. Alpine 3.25 and Fedora minimal ran from their registries as root; `getconf PAGESIZE` inside gives 16384. Rootless was not tested (brick 7). |
| ELF alignment | Works. All 3,391 ELF files of the image have their LOAD segments aligned to 64 KiB, which any page size up to 64 KiB can map. No prebuilt binary we ship is aligned to 4 KiB only. |
| jemalloc and similar | Not present. No file in the image contains jemalloc or tcmalloc, and freedesktop-sdk has no jemalloc element, so Flathub runtimes built on freedesktop-sdk do not ship it either. Flathub apps that bundle their own jemalloc built for 4 KiB pages will crash at start on 16 KiB; this has been reported for at least one Electron app. Fixed upstream in jemalloc 5.3.1 when built for larger pages; it is each app's own build. |
| Our own code that names 4096 | Nothing that breaks. The btrfs ioctl buffers (4096 bytes is the ioctl's own size), LUKS2 4096-byte sectors, the certificate slot and the RSA key size are not page sizes. Two tests assume a 4 KiB page: the accounts unit test `stuck_write` (`os/accounts/src/folder.rs`) registers 4096 bytes with userfaultfd, which needs a whole page, and `os/tests/accounts-guest.py` maps and writes 4096 bytes. Neither ran here. `rouge-test-memload` writes its pattern per 4 KiB; it still works, its mix is per 4 KiB not per page. |
| Lockdown and module signing | Works. `lockdown=integrity`, `module.sig_enforce=1`, 25 signed modules loaded. |

### What the kernel configuration loses at 16 KiB

`make olddefconfig` with 16 KiB pages turns off, on its own: 32-bit ARM programs (`COMPAT`, so no armhf binaries run; we ship none), three errata workarounds that need COMPAT, the Intel Xe GPU driver, Microsoft's Hyper-V root partition, Amlogic Meson secure power domains, and THP swap. The page tables go from 5 to 4 levels (52-bit addresses still), huge pages become 32 MiB, and the largest contiguous allocation grows to 32 MiB. (The full diff was 134 lines; every line not listed here is a version string.)

One consequence to keep in mind: freedesktop-sdk turns transparent huge pages on always. At 16 KiB a huge page is 32 MiB instead of 2 MiB, which can make some programs hold more memory. Not measured here.

## One image or two

One. The kernel's page size is a build-time choice of the kernel only. User space on aarch64 asks the kernel for the page size at run time (`AT_PAGESZ`, `sysconf(_SC_PAGESIZE)`); glibc and our programs do. Programs are linked with 64 KiB segment alignment by default on aarch64 (the aarch64 ELF ABI's maximum page size), and our whole image was checked to be so. Other distributions do the same: Fedora Asahi Remix runs Fedora's ordinary aarch64 packages on a 16 KiB kernel, and Red Hat ships a 64 KiB kernel (`kernel-64k`) beside its 4 KiB kernel for the same user space. This run shows it for ours.

What must stay the same, or be chosen once, for one disk layout to serve both kernels:

- **btrfs sectors: 4 KiB.** A 4 KiB kernel refuses btrfs with 16 KiB sectors unless built with `BTRFS_EXPERIMENTAL` (off in freedesktop-sdk); a 16 KiB kernel reads 4 KiB sectors through subpage support. btrfs-progs makes 4 KiB sectors by default (since 6.7), whatever the page size of the machine running it. We already get 4 KiB everywhere and pass no sector size. Recommendation: pass `--sectorsize 4096` explicitly, so that a future default does not change it (see changes below).
- **erofs blocks and fs-verity blocks: 4 KiB.** Both must be no larger than the page, so 4 KiB is the only size both kernels accept. Already so.
- **Swap on disk and hibernation (later, T086).** A swap signature records the page size, and a hibernation image belongs to the kernel that wrote it. A swap partition made under one kernel must be made again (`mkswap`) under a kernel of another page size. zram has no such issue: it is made at every start.
- **Apps outside the image.** Flatpak apps that bundle a page-size-bound allocator, and 32-bit ARM programs, are the known cases. They are not ours to fix.

So "Apple Silicon" is a hardware variant: a kernel element with `ARM64_16K_PAGES` (and the Apple drivers), its modules, its own UKI. Everything else is shared.

## How the root partition is found

There is no `root=` argument. The initramfs runs systemd's GPT auto-discovery: systemd-boot (and systemd-stub, if the loader did not) sets the EFI variable `LoaderDevicePartUUID` to the EFI system partition it started from; the initramfs then looks on that same disk for the partition whose type is the Discoverable Partitions root type for aarch64 (`b921b045-1df0-41c3-af44-4c6f280d3fae`) and mounts its `@os` subvolume (`rootflags=subvol=@os`). Seen in both runs: `LoaderDevicePartUUID` set, "Found device /dev/gpt-auto-root", "Mounted Root Partition".

Consequence for Apple's Virtualization framework: started through its EFI boot loader (`VZEFIBootLoader`), the same path works. Started by its direct Linux boot (`VZLinuxBootLoader`: a kernel, an initramfs and a command line, no firmware), there are no EFI variables, so nothing tells the initramfs which disk to look on, and our signed UKI and its command line are not used at all. That start needs its own command line with a `root=` (for example `root=PARTUUID=<root partition>` or `root=PARTLABEL=root`, plus `rootflags=subvol=@os` and the `composefs.digest=` value of the sealed image) and the initramfs extracted from the UKI. Not tried here.

## The tool: `os/tools/swap-kernel`

Puts another kernel into one of our images and makes a disk from it. Runs as root on Linux (here the OrbStack machine, through the shared lock).

```
swap-kernel --image IMAGE --seal-tools TOOLS --kernel VMLINUZ --modules DIR --out DISK.qcow2
            [--kit KIT] [--karg ARG]... [--drop-karg ARG]... [--required FILE] [--size 32G] [--keys DIR]
```

Inputs: the image (a CI archive or a podman reference, unsigned), the seal tools from the same artifact, the kernel's boot image, its modules tree (one release), optionally the relink kit of a kernel built with our configuration, kernel arguments to add or drop, a different list of storage modules the initramfs must hold.

What it does, in order:

1. Reads the kernel's configuration (embedded with IKCONFIG, or the `config` file in the modules tree) and checks it against `os/tools/kernel-required-options`, the list of what our user space needs (below). A missing "need" option stops it before anything is built, with the list printed. `os/tools/kernel-check` does this step alone.
2. Replaces `/usr/lib/modules/*` in the image with the given modules and kernel, runs `depmod`.
3. Without a kit (a foreign kernel): makes the initramfs with our dracut configuration in the image itself, as `seal-image` does, and drops `module.sig_enforce=1` and `lockdown=integrity` from the kernel arguments, saying so loudly: that disk is not a secured image. With a kit: `seal-image` writes the module certificate into the kernel, signs every module and makes the initramfs.
4. Flattens the image to one layer and checks that file capabilities survived.
5. Seals with throwaway TEST keys (`os/tools/seal-image`: the composefs digest, the UKI, signed), installs with `os/tools/make-disk-subvol`, writes a qcow2.

What it is not: a variant build. The kernel does not come from a BuildStream element, the image is flattened, the keys are throwaway, Secure Boot is not exercised, and nothing is measured against reproducibility. It is for trying a kernel on our user space.

Time: 9.5 minutes (571 s) beside a running VM, 18 minutes beside a kernel build.

### What our user space needs from any kernel

`os/tools/kernel-required-options` holds the list with the reason for each. In short:

- Start-up: `EFI`, `EFI_STUB`, `BLK_DEV_INITRD`, `RD_ZSTD`, `EFI_PARTITION`, and systemd's usual needs (`DEVTMPFS`, `TMPFS` with ACLs and xattrs, `AUTOFS_FS`, `FHANDLE`, `CGROUPS`, `MEMCG`, `CGROUP_BPF`, `BPF_SYSCALL`, `SECCOMP_FILTER`, namespaces including `USER_NS`, `INOTIFY_USER`, `SIGNALFD`, `TIMERFD`, `EPOLL`, `UNIX`).
- The root: `BTRFS_FS` with `BTRFS_FS_POSIX_ACL`; `EROFS_FS` with `EROFS_FS_XATTR` and `EROFS_FS_SECURITY`; `OVERLAY_FS`; `FS_VERITY`; `BLK_DEV_LOOP`; `CRYPTO_SHA512` and `CRYPTO_SHA256`; `VFAT_FS` with `NLS_CODEPAGE_437` and `NLS_ISO8859_1` for the EFI system partition. btrfs, erofs and overlay may be modules: the initramfs carries them.
- Accounts: `BLK_DEV_DM`, `DM_CRYPT`, `CRYPTO_AES`, `CRYPTO_XTS`, `CRYPTO_USER_API_HASH`, `CRYPTO_USER_API_SKCIPHER`, `KEYS`.
- Memory: `SWAP`, `ZRAM`, `ZRAM_BACKEND_ZSTD`.
- Apps: `FUSE_FS`.
- Wanted, not required: `ZSWAP`, `SECURITY_LOCKDOWN_LSM`, `MODULE_SIG`, `TCG_TPM` with `TCG_TIS`/`TCG_CRB` (without a TPM the machine area is not opened; a Mac has none), `PSTORE` and `EFI_VARS_PSTORE` (crash logs), `TUN` and `NETFILTER` (podman networks), the virtio drivers for VMs, `USERFAULTFD` (one test), `IKCONFIG_PROC`.

Kernel arguments our image sets (from `/usr/lib/bootc/kargs.d`, signed into the UKI): `rw rootflags=subvol=@os rd.shell=0 rd.emergency=reboot systemd.volatile=state lockdown=integrity module.sig_enforce=1`, plus `composefs.digest=v1-sha512-12:<digest>` and `composefs=<id>` written by sealing, plus the console and `panic=10` from the image. `systemd.volatile=state` is the TEST image's (in-memory `/etc` and `/var`).

### The Mac project's kernel, checked

Its kernel (7.3.9-based, 16 KiB, 1,415 options set, 161 modules), read only, was given to the tool. It stops at the check, as expected: 13 required options are missing. Needed: `BTRFS_FS_POSIX_ACL`, `EROFS_FS`, `EROFS_FS_XATTR`, `EROFS_FS_SECURITY`, `FS_VERITY`, `CRYPTO_SHA512`, `VFAT_FS`, `NLS_CODEPAGE_437`, `NLS_ISO8859_1`, `CRYPTO_USER_API_HASH`, `CRYPTO_USER_API_SKCIPHER`, `ZRAM_BACKEND_ZSTD`, `FUSE_FS`. Wanted and absent: `ZSWAP`, `SECURITY_LOCKDOWN_LSM`, `MODULE_SIG`, the TPM drivers, `PSTORE` and `EFI_VARS_PSTORE`, `NETFILTER`, `USERFAULTFD`. Once rebuilt with these, the same command makes a disk from it.

## CI

Not used. The aarch64 jobs of the base workflow build the image and lint it; they boot nothing (the hosted arm64 runners have no KVM, and a boot under TCG did not finish in 35 minutes, spec 08 section 6.2). So a branch with the 16 KiB switch would show that the real element builds with freedesktop-sdk's toolchain and passes its build-time checks, and no more: one to two hours of runners and a kernel cache entry of several GB, for a result this run already gives except for the toolchain. Worth doing once, when the Apple Silicon kernel element is written, not before.

## Changes made with this study

None was needed for 16 KiB to work. They were made in the same change as this spec, each small and separate:

1. `mkfs.btrfs --sectorsize 4096` is now explicit in our three calls: the root (`os/tools/make-disk-subvol`), each account's folder (`os/accounts/src/folder.rs`) and the machine area (`os/files/machine-area/rouge-machine-area`). So one disk layout stays readable by 4 KiB and 16 KiB kernels whatever btrfs-progs' default becomes.
2. The two tests that assumed a 4 KiB page use the page size: the accounts unit test `stuck_write` (`sysconf(_SC_PAGESIZE)`) and the FUSE write in `os/tests/accounts-guest.py` (`mmap.PAGESIZE`).
3. [Spec 28](28-hardware-profiles.md) points here: Apple Silicon is a hardware variant on the shared aarch64 user space, with the 4 KiB rules above.
4. The tool is in the tree: `os/tools/swap-kernel`, `os/tools/kernel-check` and the list `os/tools/kernel-required-options`, with its guide [os/docs/another-kernel.md](../os/docs/another-kernel.md). The list sits beside the tools and not in `os/files/kernel`, because that folder is a source of the kernel element: a file added there would rebuild the kernel for nothing.

## What could not be verified

- Apple hardware itself (out of scope), and Apple's Virtualization framework (not tried; the direct-boot case is analysed above).
- The real element's build with freedesktop-sdk's toolchain at 16 KiB (no CI run).
- Secure Boot under 16 KiB (no Secure Boot firmware under HVF; covered for 4 KiB under TCG by T195).
- Flathub's runtimes and apps on 16 KiB (only reasoned: no jemalloc in freedesktop-sdk; apps that bundle their own may crash). Nothing was installed from Flathub.
- Rootless podman, the updates suite, the other accounts parts (A, B, C to F, P), and the graphics tests (G1, G2) on 16 KiB.
- Memory use with 32 MiB transparent huge pages.
