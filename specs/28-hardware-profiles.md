# 28 — Hardware differences: which need their own image, and the first Nvidia proof

**Status: decided, 2026-12-15 ([D142](../decisions/D142-base-and-nvidia-images.md)).** The owner took the design of section 8: a base image and an Nvidia image, built from the same commit and released together, with small hardware differences in every image, switched on by detection. Sections 2 to 9 are the evidence it rests on; section 10 is the first proof on hardware. Nvidia's files may be published, unmodified and with Nvidia's licence ([D156](../decisions/D156-nvidia-files-in-published-images.md), 2026-12-16), so the lab's TEST image built from `main` carries Nvidia's driver (section 10.6). No image for older cards on the closed 580 driver ([D160](../decisions/D160-no-third-image-for-older-nvidia-cards.md)): they run the base image. The product's Nvidia image, `rouge-nvidia`, is built and tested beside the base on `main` since 2026-12-17 (the merge of `base/nvidia-image`, section 8.10); it is not published to a registry yet.

D137 set the direction: one image, with a profile per machine. The owner has since said three things (2026-12-15):

- He is wary of add-ons that are not delivered and updated together with the base image, and of the extra complexity.
- If Nvidia is the only addition large enough to justify it, a separate image is justified. Later he added that it need not be the base image's layers plus one: the image will most likely be cut into layers by a content-based tool (chunkah, as Universal Blue's BuildStream image does), which does not guarantee shared layers between two images. What matters is that the Nvidia image is built from the same elements in the same commit, sealed and signed on its own, and always released together with the base.
- He asked whether some hardware needs a different kernel, as Bazzite ships one.

This document therefore counts the real candidates first, on two separate axes: extra files, and a different kernel build. It then designs around the result. Section 10 records the first Nvidia driver built for our image. It went into the lab's TEST image only.

Claims about other projects carry a link. Anything not confirmed from a primary source (the kernel, the project's own repository or documentation, the vendor) is marked **(unverified)**.

## 1. What was decided (D142)

- **Large additions: Nvidia only.** On x86_64, Nvidia's driver is the only addition too large, too proprietary or too conflicting to put in every image (section 4). Everything else realistic is in the kernel tree and linux-firmware, or is a small module or package that can sit in every image and load on detection.
- **Kernel builds: one per architecture.** One kernel build with a broad configuration serves every realistic x86_64 machine and generic aarch64. Apple Silicon is the exception: it needs a different kernel tree and page size, so it is a separate image whatever we decide here (section 5).
- **Images:** x86_64 gets two, the base and Nvidia (the base's elements plus Nvidia's). The Nvidia image need not be the base's layers plus one: shared layers are welcome, not required (D141). aarch64 gets one, plus an Apple image if Apple Silicon is taken on. A third x86_64 image, for older Nvidia cards on the closed 580 driver, is undecided (Q135); it would be worth it at most until that driver's support ends (section 6).
- **Every image is one signed unit.** The Nvidia image is built, sealed and published in the same run as the base, from the same commit. Its modules are built against that run's kernel and signed in the same sealing step. Driver and kernel can never be out of step (sections 7 and 8).
- **Small differences** (module options, quirks, power tuning, udev rules, small firmware, small modules) live in every image and are switched on by detection, matched on DMI and PCI identifiers (section 8.6).
- **What would change this:** per-processor-level kernels in the manner of CachyOS (D132) would multiply the count, the Nvidia image included (section 6).

## 2. What has to be delivered for Nvidia

Measured on driver 620.85.02 (x86_64, the package Nvidia publishes, 64-bit files only):

| Part | Size, uncompressed | Needed for |
| --- | --- | --- |
| GSP firmware (`gsp_*.bin`, `ucodes_*.bin`) | 99 MB | Any use of the card with the open modules |
| Open kernel modules (4 `.ko`, built here) | see section 10 | Any use |
| `nvidia-smi` and `libnvidia-ml` | 4.4 MB | Monitoring; the lab proof |
| The libraries a Wayland desktop would use (EGL, GLX, GLES, Vulkan through the GLX library, GBM and Wayland glue, shader compiler, ray-tracing core) | 245 MB | A desktop. The list is my estimate of the desktop's needs; nothing was run |
| All 64-bit userspace libraries and tools | 871 MB | The above plus CUDA, OpenCL, OptiX, NGX, video encode and decode, the X driver, settings tools |

For scale, the image today is 5.3 GB uncompressed. Firmware is 1.0 GB of that and kernel modules 0.66 GB (Q107).

## 3. The criteria, in order

1. **Updated atomically with the base, in one signed unit.** The kernel, its modules, the firmware and the userspace that talks to the modules must be what one release shipped. They are signed once, switched together and rolled back together. An option where the driver can ever be out of step with the kernel or the OS version needs a very strong reason (the owner, 2026-12-15).
2. **Inside the integrity guarantee** (D102, D103): every file verified on read, every module signed with our key.
3. **Simplicity:** how many images, signatures, tests and moving parts.
4. **Size** on disk and in every update, for users with and without the hardware.
5. **What happens when detection is wrong**, or the hardware changes.

## 4. The candidates: hardware that needs more than the base

Every hardware-specific addition with a real case found, sorted by class. "Verified" means confirmed from a primary source; "partly" means some points are; "unverified" means press, forums or memory only.

**Classes:**

- **Variant:** needs its own image.
- **Detect:** sits in every image and is switched on by detection.
- **In-tree:** nothing to add beyond the kernel and linux-firmware.
- **Out:** out of scope, or cannot be shipped.

### 4.1 x86_64

| Addition | What it needs | Size | Conflicts with the base? | Different kernel? | Class | Sources, status |
| --- | --- | --- | --- | --- | --- | --- |
| Nvidia, Turing and newer (RTX 20 to 50) | Open modules built outside the tree, GSP firmware, proprietary userspace | ~0.35 GB for a desktop, ~1 GB with CUDA (section 2) | Takes the card from `nouveau` | No | **Variant** | Verified (sections 2 and 10; [open-gpu-kernel-modules](https://github.com/NVIDIA/open-gpu-kernel-modules)) |
| Nvidia, Maxwell to Volta (GTX 900, 1000, Titan V) | Closed modules of the 580 branch, the last one for these cards ([Nvidia forum](https://forums.developer.nvidia.com/t/unix-graphics-feature-deprecation-schedule/60588/13)) | Similar to the above | Yes: same module names as the open driver (`nvidia.ko` and the rest), so the two cannot share an image. Universal Blue builds them as separate groups ([ublue-os/akmods](https://github.com/ublue-os/akmods)) | No | **Variant**, optional | Partly. Security updates until October 2028: unverified, press only ([Tom's Hardware](https://www.tomshardware.com/pc-components/gpu-drivers/nvidia-to-axe-maxwell-pascal-and-volta-gpus-with-end-of-driver-support-580-series-drivers-will-be-the-last-to-support-gtx-900-and-1000-cards)) |
| Nvidia, Kepler and older (470, 390) | Dead branches; 470's last update was in June 2024 ([Ubuntu](https://discourse.ubuntu.com/t/action-required-ubuntu-to-retire-legacy-nvidia-graphics-drivers-470/77725)) | | | | **Out** (`nouveau`) | Partly |
| Nvidia's in-tree `nova` driver | Mainline, but "not yet ready for end users" as of October 2026 | | | | Not yet a replacement | Unverified ([Phoronix](https://www.phoronix.com/news/Nova-Driver-LPC-2026)); kernel docs: [nova](https://docs.kernel.org/gpu/nova/index.html) |
| AMD and Intel GPUs | In-tree drivers, firmware in linux-firmware | Already in the image (AMD's firmware is about 26 MB in Arch's split package, [Arch](https://archlinux.org/packages/core/any/linux-firmware-amdgpu/)) | | No | **In-tree** | Verified |
| Broadcom BCM4352 and BCM4360 Wi-Fi | Closed `wl` module; b43 and brcmfmac do not cover these chips ([kernel docs](https://wireless.docs.kernel.org/en/latest/en/users/drivers/b43.html)) | Small | No | No | **Detect**, if wanted: an old, unmaintained closed module, so the owner may prefer **Out** | Verified |
| Intel IPU6 and IPU7 webcams | IPU6 is in mainline; IPU7 is in staging (unverified); the open path is libcamera's software ISP ([kernel docs](https://www.kernel.org/doc./html/next/driver-api/media/drivers/ipu6.html), [FOSDEM 2026](https://fosdem.org/2026/events/attachments/TKSK3G-libcamera-softisp/slides/263009/libcamera_r0fvfbu.pdf)). Intel's own stack needs an out-of-tree module and closed binaries ([intel/ipu6-camera-hal](https://github.com/intel/ipu6-camera-hal)) | Small (libcamera) | No | No | **Detect** (open path) | Partly |
| Fingerprint readers | Upstream libfprint covers many ([NEWS](https://bazaar.launchpad.net/~registry/libfprint/master/view/1498/NEWS)); some Goodix readers need closed "TOD" binaries and a forked libfprint | Small | The fork replaces libfprint | No | **In-tree / upstream** for supported readers; TOD **Out** | Partly; TOD unverified |
| DisplayLink docks | Out-of-tree `evdi` module plus Synaptics' closed DisplayLinkManager ([Synaptics release notes](https://www.synaptics.com/sites/default/files/release_notes/2026-06/DisplayLink%20USB%20Graphics%20Software%20for%20Ubuntu6.3-Release%20Notes.txt), [evdi](https://github.com/DisplayLink/evdi)) | A small module plus tens of MB (unverified) | No | No | **Detect**, if the owner wants closed userspace in every image; else **Out** | Verified |
| MediaTek MT7927 Wi-Fi | Patches still in review in April 2026 ([LKML](https://lkml.iu.edu/2603.3/07309.html)) | Small | No | No | **In-tree** once merged | Unverified that it merged |
| Small out-of-tree modules Universal Blue ships: xone, xpadneo, v4l2loopback, openrazer, nct6687d, zenergy, system76 and others ([ublue-os/akmods](https://github.com/ublue-os/akmods)) | Built against our kernel, signed in our step | Small each | No | No | **Detect**, chosen one by one | Verified (list) |
| Handhelds (Steam Deck, Legion Go, ROG Ally) | Mostly upstream by 7.1 ([Phoronix](https://phoronix.com/news/lenovo-go-s-hid-linux-7.1)); the ROG Ally lags (unverified) | Small | No | Mostly no (section 5) | **In-tree / Detect** | Partly |
| Microsoft Surface (touch) | linux-surface patches, not upstream ([linux-surface](https://github.com/linux-surface/linux-surface/wiki/Home)) | | | Yes: kernel patches | **Out** for now | Unverified |
| Intel Macs with T2 | apple-bce driver not merged; Wi-Fi firmware taken from macOS ([t2linux](https://wiki.t2linux.org/state)) | | | Yes | **Out** | Partly |
| ZFS | Not hardware; licence | | | | **Out** | Not checked |

### 4.2 aarch64

| Addition | What it needs | Different kernel? | Class | Sources, status |
| --- | --- | --- | --- | --- |
| Apple Silicon | Asahi's kernel tree: GPU, display (DCP) and cpuidle drivers still outside mainline; 16K pages; m1n1 and U-Boot to boot; firmware from the macOS install ([Asahi, 7.2 report](https://asahilinux.org/2026/08/progress-report-7-2/), [Asahi docs](https://asahilinux.org/docs/sw/broken-software/)) | **Yes**: another tree and a conflicting page size | **Own image**, if taken on | Verified, except the boot chain and firmware (unverified in this pass) |
| Snapdragon X laptops | Mainline drivers and device trees. One signed UKI can carry many device trees: systemd-stub picks one by the firmware's `compatible` string or by SMBIOS identifiers (`.dtbauto`, `.hwids`; [systemd-stub](https://www.freedesktop.org/software/systemd/man/latest/systemd-stub.html)). Some firmware is in linux-firmware for some laptops; others need firmware copied from Windows ([aarch64-laptops](https://aarch64-laptops.github.io/laptop/thinkpad-t14s), [qcom-firmware-extract](https://dyn.manpages.debian.org/testing/qcom-firmware-extract/qcom-firmware-extract.8)) | No | **Detect** (device trees in the UKI); laptops whose firmware we cannot ship are **Out** | Partly |
| Nvidia on Arm (GB10-class desktops) | The open modules build for aarch64, but the machines run Nvidia's patched kernel with 64K pages today ([community repo](https://github.com/RageLtd/linux-dgx-spark), [Red Hat](https://developers.redhat.com/articles/2026/06/23/building-custom-red-hat-enterprise-linux-kernel-nvidia-dgx-spark)) | Yes, today | **Out** until mainline runs them; then an aarch64 Nvidia image | Unverified |
| Raspberry Pi, Rockchip boards, MediaTek Chromebooks | Boards and non-UEFI firmware paths | | **Out**: not desktop targets | Partly |

### 4.3 The answer

On x86_64, **Nvidia with the open modules is the only candidate that needs its own image.** The closed 580 driver for older cards would be a second one, optional and time-limited. On aarch64, nothing needs its own image today: the Apple Silicon image comes from its kernel, not from an addition. A few small closed parts (Broadcom `wl`, DisplayLink) are borderline. They are small, so their question is licence and maintenance, not image count; the owner may prefer to leave them out.

**Apple Silicon and the page size (T211, 2026-12-18).** The page size does not make Apple Silicon a separate user space. Our aarch64 TEST image, unchanged but for a kernel built with 16 KiB pages and its modules, starts and passes the checks and suites that were run ([spec 36](36-page-sizes.md)). So the Apple image is a hardware variant on the shared aarch64 user space: its own kernel element, modules and signed kernel image, everything else the same. One disk layout serves both page sizes if every on-disk block stays at 4 KiB: btrfs sectors (now passed explicitly to `mkfs.btrfs`), erofs blocks and fs-verity blocks. How to try another kernel on our image: [os/docs/another-kernel.md](../os/docs/another-kernel.md). Recording this as the variant decision is pending.

## 5. Kernel builds

| Target | One kernel with a broad configuration? | Why | Status |
| --- | --- | --- | --- |
| Ordinary x86_64 laptops and desktops, the Framework 13 (Intel, AMD) and the lab's Alienware included | Yes | Everything in tree; quirks, module options and firmware handle the rest | Alienware verified on our 7.3.8 kernel (spec 25 section 7); Framework not checked (unverified) |
| Nvidia machines | Yes | Nvidia is added modules, not a kernel change (section 10) | Verified in the lab, section 10 |
| Handhelds | Mostly | Most fixes are upstream by 7.1. Bazzite carries the remaining patches in a shared gaming kernel ("OGC", on 7.2) whose rule is that every patch is on its way upstream or deliberately temporary ([PCGH](https://www.pcgameshardware.de/Linux-Software-26761/News/Bazzite-44-HDMI-2-1-VRAM-Overcommit-Kernel-7-2-1551846/), [It's FOSS](https://itsfoss.com/news/open-gaming-collective-launch/)) | Unverified, press only |
| Generic aarch64 (Snapdragon X, Arm servers) | Yes, with 4K pages and device trees in the UKI | | Partly |
| Apple Silicon | **No** | Asahi tree, 16K pages (section 4.2) | Verified |

**Why Bazzite has its own kernel and Bluefin and Aurora do not.** Bazzite targets handhelds and gaming. Its kernel used to add handheld patches and the BORE scheduler on top of Fedora's ([COPR](https://copr.fedorainfracloud.org/coprs/it-kenzy/Bazzite-Kernel)). Since August 2026 it uses the shared gaming kernel above (unverified, press). Bluefin and Aurora follow Fedora CoreOS's kernel for stability (unverified: [forum](https://universal-blue.discourse.group/t/question-about-kernel-versions-new-aurora-user/6141), no official statement found). For us, a handheld patch would be a change to our one kernel, upstream-bound, rather than a second kernel, unless a patch conflicts with other hardware.

**The Macs the owner named.** The MacBook Air M5 exists ([Apple, March 2026](https://www.apple.com/newsroom/2026/03/apple-introduces-the-new-macbook-air-with-m5/)). Asahi's M5 support is early bring-up only, not in its installer. The M3 is supported since September 2026, and the M4 and M5 Pro or Max boot only to a text console ([Asahi, 7.2 report](https://asahilinux.org/2026/08/progress-report-7-2/), [Asahi, 7.3 report](https://asahilinux.org/2026/11/progress-report-7-3/)). The Mac mini M6 exists ([Apple, August 2026](https://www.apple.com/newsroom/2026/08/apple-unveils-a-more-powerful-mac-mini-featuring-the-all-new-m6-and-m5-pro/)), and Asahi has not mentioned the M6 at all. Neither machine can run Linux usefully today.

**Performance tuning (D132).** CachyOS ships several kernels: by scheduler (BORE, EEVDF, BMQ and others), and by processor level (generic, x86-64-v3, x86-64-v4, Zen 4). Only its default kernel is built with Clang ThinLTO and profiles ([CachyOS wiki](https://wiki.cachyos.org/features/kernel/); spec 24 sections 1 and 2). For us:

- **One tuned kernel for everyone** (scheduler settings, tick rate, preemption, sched-ext at run time) adds no image. A scheduler loaded at run time through sched-ext needs no second kernel.
- **Per-level builds** (x86-64-v3 and v4) would be a kernel variant each, and so an image each, multiplied by Nvidia. Spec 24 records that the independent evidence for per-level gains is small: about 1% for most packages on Ubuntu ([Ubuntu](https://discourse.ubuntu.com/t/introducing-architecture-variants-amd64v3-now-available-in-ubuntu-25-10/71312)).

This is Q119's to decide, not this document's.

## 6. How many images

The number of images per architecture is the number of kernel builds times the number of large additions, plus one for the base. Nvidia's modules are built against one kernel, so each kernel needs its own Nvidia image.

| Architecture | Kernel builds | Large additions | Images |
| --- | --- | --- | --- |
| x86_64 | 1 | Nvidia (open) | **2**: base, Nvidia |
| x86_64, if older Nvidia cards are supported | 1 | Nvidia open, Nvidia 580 | **3**, until the 580 branch ends |
| aarch64 | 1 (4K pages) | none | **1** |
| aarch64 with Apple Silicon | 2 (generic, Asahi 16K) | none | **2** |
| x86_64 with per-level kernels (generic, v3, v4) | 3 | Nvidia | **6** |

What would make the count grow:

- processor-level kernels;
- a second kernel for handhelds, if a needed patch cannot go into the one kernel;
- Nvidia on Arm once it runs on mainline (+1 on aarch64);
- a second large closed stack, which I did not find.

## 7. The options compared

### 7.1 Everything in every image, switched on by detection

Nvidia's modules, firmware and userspace go into the one image of each architecture. The kernel loads `nvidia` through its PCI aliases only on a machine with a supported card.

- **Atomic:** yes, one signed unit.
- **Simplicity:** the simplest, with one image.
- **Size:** every user carries about 0.35 GB for a desktop's needs, or about 1 GB with CUDA, and downloads whatever part of it changes, which is at least the modules at every kernel update.
- **Licence:** Nvidia's proprietary files go to every user (section 9).

This remains a valid choice if the owner accepts both costs.

### 7.2 A separate Nvidia image, built and released with the base

**Chosen** (D142), and detailed in section 8.

- **Atomic:** yes.
- **Simplicity:** costs one more seal, test pass and published image per architecture, and a switch offered when the GPU changes.
- **Size:** nothing for users without the card.
- **Prior art:** Universal Blue publishes separate Nvidia images (`bazzite-nvidia` and others). Their modules are built centrally and signed with its own key, which users enroll as a MOK at first boot ([ublue-os/akmods](https://github.com/ublue-os/akmods), [Bluefin docs](https://docs.projectbluefin.io/installation), [ublue-os/bazzite](https://github.com/ublue-os/bazzite)). ChromeOS builds one image per board ([Chromium OS developer guide](https://www.chromium.org/chromium-os/developer-library/guides/development/developer-guide/)).

### 7.3 Signed system extensions, selected at boot

The Nvidia files as a `systemd-sysext` image with a signed dm-verity root hash, merged over `/usr` when the card is detected.

- **Atomic: no.** The extension is a separate file that bootc does not manage, tied to an OS release only by its `extension-release` file ([systemd-sysext](https://www.freedesktop.org/software/systemd/man/latest/systemd-sysext.html)). Flatcar ships Nvidia this way, and an extension for one release is not loaded after an update until the matching one is fetched ([Flatcar](https://www.flatcar.org/docs/latest/sys-ext/), [Flatcar Nvidia](https://www.flatcar.org/docs/latest/os-config/host-config/using-nvidia/)). We would need our own updater to fetch it before the restart. Until then the driver can be out of step: the case the owner does not want.
- **Integrity:** possible. The kernel can check a signed root hash (`DM_VERITY_VERIFY_ROOTHASH_SIG`, [kernel docs](https://docs.kernel.org/admin-guide/device-mapper/verity.html)). Our image masks sysext today (spec 21 section 2.7).
- **Timing:** extensions merge after udev has started, so a re-trigger is needed. An extension's own `modules.dep` would hide the kernel's (unverified).
- **Size:** the one advantage: only Nvidia machines carry it.
- **Not chosen.**

### 7.4 Other mechanisms

- **ChromeOS's DLC** keeps only the hash in the verified root and downloads the payload ([dlcservice](https://chromium.googlesource.com/chromiumos/platform2/+/HEAD/dlcservice/docs/developer.md)).
- **Ubuntu Core's kernel components** tie Nvidia's modules one to one to a kernel snap revision ([Ubuntu Core](https://documentation.ubuntu.com/core/how-to-guides/cuda-workloads/), [kernel-team list](https://lists.snapcraft.io/archives/kernel-team/2025-January/156217.html)).

Both are option 7.3 with a purpose-built updater.

- **UKI add-ons** are too small for a driver. They could carry a machine profile's kernel options, but cannot be revoked and sit outside bootc's updates (spec 21 section 2.7).
- **Building on the machine** (akmods, DKMS: [RPM Fusion](https://rpmfusion.org/Howto/NVIDIA)) signs modules with a key on the machine. That breaks D102. Rejected.

## 8. The design: a base image and an Nvidia image

### 8.1 What is built

From one commit, in one CI run, per architecture with an Nvidia image:

- `rouge`: the base, as today.
- `rouge-nvidia`: the same elements plus `nvidia/kernel-modules.bst` and Nvidia's userspace and firmware. These are the elements of section 10, with the desktop's libraries added.

Both are composed from the same BuildStream artifacts. The base is built once. The Nvidia modules depend on the kernel element, so every kernel change rebuilds them in the same run.

### 8.2 What is built once, and what twice

BuildStream's cache means that every element the two images share is built once. What runs once per image:

- **The final assembly:** the compose of the image's tree, with its integration commands (section 8.9), and the OCI export.
- **The cut into layers**, whatever tool does it. Shared layers between the two images would save storage and download, but they are not a condition of this design: a content-based cutter such as chunkah does not guarantee them (the owner, 2026-12-15). Measured with layerkeep (spec 29) on the lab's TEST image, which holds Nvidia's elements, against the base image of the same build (CI run 49603069324, x86_64): 93 layers against 92. Nvidia's modules and userspace each get a layer of their own (36 MB and 108 MB). Shared layers whose content differs: the two generated layers holding the regenerated module index and `/etc/ld.so.cache`, which Nvidia's files change (section 8.9); and, from TEST-image differences rather than Nvidia's, the generated layer holding `os-release` and two bins of the `rouge` tier (`test/nvidia-lab.bst`, `test/autologin.bst`). The kernel's own layer is identical in both. One more differs because of the layer budget: with 62 bins, at most 38 components get a layer of their own; the base has 37 and the TEST image 39, so the smallest (`dictionaries.bst#usr/share/locale/ca`, 18 MB) moves into a shared bin in the image with Nvidia and is listed in layerkeep's report as `big_but_shared`. A real Nvidia image would hit the same limit. So, at the merge with `main`, the budget (`max_layers` in `os/files/oci/layers/config.json`) went from 100 to 110: room for 48 components of their own. Measured after the merge (base run 49923653103, x86_64, budget 110): the base image has 37 components of 16 MiB or more and 93 layers, the TEST image with Nvidia's elements 39 and 97 layers; nothing shares a bin for lack of budget (`big_but_shared` empty in both), and the two lists of components with a layer of their own differ only by `nvidia/kernel-modules.bst` and `nvidia/userspace.bst`. 110 leaves 9 components of room for the product's Nvidia image (desktop libraries, section 2) and our own growth, and with the seal layer, 111 layers stays under Docker's limit of 128 (spec 29 section 11.4). Raising the budget moves nothing in the base image: its 37 large components already had a layer each. The image job now prints these counts on every build (`layerkeep_rouge`, `layerkeep_rouge-test` in `image-x86_64.txt`), so a component pushed into a shared bin shows there.
- **Sealing and signing** (section 8.3): module signing over the whole module tree, the initramfs, the UKI, and the digest check.
- **The tests** of section 8.7.

The Nvidia elements themselves (modules, firmware, userspace) are built once per kernel and architecture.

### 8.3 Sealing and signing

Each image is sealed on its own: its own composefs digest, its own signed UKI, its own module signing. The Nvidia modules are signed by the same step with the same key as every other module. Neither initramfs carries an Nvidia module or firmware, and nothing of Nvidia's is needed to mount the root. The Nvidia image's initramfs still differs from the base's, by the modprobe settings dracut copies into it (seen in the lab: section 10.3). Both images carry the same version number, for rollback protection (spec 21 section 5).

### 8.4 Choosing the image at install

**Decided (D428, 2026-12-26): one USB stick holds both images**, and the installer picks. Measured on `main` that day (run 51928339406): 84 of `rouge-nvidia`'s 94 layers are the base image's; the other ten are 400 MB, about 165 MB compressed, beside the base image's 1.1 GB. Measured again on 2026-12-27 (T1759), with the computing and video libraries (T1562) and the boot image: 84 of 95 layers, about 0.72 GB on the stick and 0.25 GB of download. The stick keeps both in one file store, so each shared file is there once.

The installer reads the PCI bus. A display controller from vendor `10de` that the open driver supports means `rouge-nvidia`; anything else means `rouge`. The list of supported device IDs ships with the driver, machine-readable (`supported-gpus/supported-gpus.json` in Nvidia's package). The modules' own PCI aliases do not help: they take every Nvidia card, old ones too. The installer takes a card with a device number from `1E00` up, the build compares that rule with the list, and a card that cannot be read means `rouge` (T1759). Both images keep `nouveau`, so a machine on the wrong image still shows a picture.

### 8.5 When the GPU changes

- **An Nvidia card added to a base machine** runs on `nouveau`, slower but working. The system notices the card at boot and offers to switch: one `bootc switch` to `rouge-nvidia` and one restart, atomic, with the old image kept as the rollback.
- **The card removed from an Nvidia machine:** the modules no longer load and the system runs on the other GPU. The system offers to switch back, to save space and keep proprietary files off the machine.
- **A card that only the closed driver supports** (GTX 900 and 1000 series and older) runs `rouge`, on `nouveau`: there is no image on the closed 580 driver ([D160](../decisions/D160-no-third-image-for-older-nvidia-cards.md)). Which image a machine gets is the hardware profile's choice (section 8.4), not the Nvidia image's.
- **Choosing between `nvidia` and `nouveau`:** in `rouge-nvidia`, `nouveau` is turned off. As built (section 8.10) that is for every Nvidia card, by one `blacklist nouveau`, so an older card put on `rouge-nvidia` by mistake stays on the firmware's framebuffer; a rule limited to the cards the open driver supports, generated from the driver's own device list, is not built, and with D160 it matters only for a machine on the wrong image. In `rouge`, nothing changes.

### 8.6 Small differences: in every image, by detection

Module options, quirks, power and sleep tuning, udev rules, mixer settings and small firmware all ship in every image, as signed files in the verified tree. They are applied when the machine's DMI and PCI identifiers match. Profiles (D137) are that data, layered between the image and the user's settings (Q133).

Kernel command-line options are avoided per machine: the command line is signed into the UKI and is the same for every machine running an image. Where a module option or a sysfs setting does the same job, it is used instead. If a machine ever needs an early boot option that cannot be set otherwise, the choices are a signed UKI add-on or a change for everyone. That is an open question.

On aarch64, device trees for laptops whose firmware supplies none go into the one UKI, chosen by systemd-stub (`.dtbauto`). A machine family whose own boot loader hands the kernel its device tree carries none in the UKI: Apple Silicon is such a family by the account of the project that supports it (not tested by us), and our UKI carries no device tree today.

### 8.7 CI: building and testing both

- **Build:** the image job builds both images in one BuildStream invocation. Measured cost of the Nvidia elements on a hosted runner: section 10.3.
- **Seal and publish:** two seals per architecture, same key, same job. Both images are published under the same version tag, and only together: if either fails a test, neither is released.
- **Tests in the emulator** (integrity, update, accounts) run on the base. The Nvidia image gets the integrity suite too: its seal, its digest, and its signed Nvidia modules (tamper test T8 applies). In the emulator, with no Nvidia card, it must also boot without loading the Nvidia modules.
- **A cross-image update test:** base to Nvidia and back with `bootc switch`, in the emulator.
- **Hardware:** the lab's Nvidia machine (Station01) runs `rouge-nvidia` and checks that the modules load, that a display comes up through `nvidia-drm`, and that `nvidia-smi` sees the card. With the desktop: a Wayland session, sleep and resume. A lab machine with only an AMD or Intel GPU runs `rouge`.
- **CI time:** roughly twice the post-build stages per architecture with an Nvidia image. The build itself grows only by the Nvidia elements.

### 8.8 Kernel modules and the exact kernel

- **Built against it:** the module element depends on the kernel element.
- **Version string:** the kernel refuses a module whose `vermagic` (release, SMP, preemption and other flags) differs ([vermagic.h](https://github.com/torvalds/linux/blob/master/include/linux/vermagic.h)). Our kernel has no `MODVERSIONS`, so there are no per-symbol checksums. The build checks `vermagic`, and resolves every symbol against the kernel's `System.map` and modules with `depmod` (section 10.1).
- **Signed with our key:** `MODULE_SIG_FORCE` and lockdown refuse anything else.
- **Userspace that matches the modules exactly:** Nvidia's libraries refuse a kernel module of another version. Both come from one release, pinned in one pair of elements, in one image.

### 8.9 What adding Nvidia's files changes in the rest of the tree

The owner asked whether adding Nvidia changes anything beyond the added files: generated indexes and caches, integration commands, conflicting files. What I found. "Seen" means observed on the lab machine or in our build; the rest is read from Nvidia's package manifest or inferred.

| What | Changes? | How it is handled |
| --- | --- | --- |
| The kernel's module index (`modules.dep`, `modules.alias`, `modules.symbols` and their `.bin` forms) | **Yes.** These files belong to the kernel element and are regenerated by `depmod` | An integration command of `nvidia/kernel-modules.bst` reruns `depmod` in the composed tree (section 10). The kernel element's files are overwritten in the Nvidia image only. In the layered image (spec 29) they are recorded as changed by integration and go to the generated component `gen:usr/lib/modules`, not the kernel's layer, so the kernel's own layer stays the same in both images (seen, CI run 49603069324). Sealing signs the four modules with the others and its digest check passes (2179 modules signed against 2175 in the base) |
| Module signing at sealing | Four more modules signed, by the same step and key | Nothing to do (section 10) |
| The initramfs | **Yes, by one file** (seen). Rebuilt by dracut during sealing; dracut copies the image's modprobe settings (`/usr/lib/modprobe.d/`) into it. No Nvidia module or firmware goes in | Nothing to do: the settings are part of the image and are signed with it in the UKI. Nothing of Nvidia's is needed to mount the root |
| The dynamic linker's cache (`/etc/ld.so.cache`) | **Yes.** freedesktop-sdk's `integration/ldconfig.bst` runs `ldconfig` when the image is composed; `ldconfig.service` runs it again at boot (seen active on the machine) | Nothing to do: it is generated, inside the sealed tree |
| GL, EGL, Vulkan and GBM vendor files | **Yes, a placement question.** In freedesktop-sdk's layout, `GL/glvnd/egl_vendor.d`, `GL/vulkan/icd.d`, `GL/lib/gbm` and `GL/egl/egl_external_platform.d` (under `/usr/lib/x86_64-linux-gnu/`) are links into Mesa's own tree, `GL/default/` (seen on the machine) | Nvidia's `10_nvidia.json` (EGL vendor), `nvidia_icd.json` and `nvidia_layers.json` (Vulkan), `nvidia-drm_gbm.so` (GBM backend) and `*_nvidia_*.json` (EGL platforms) must be added inside those directories. Replacing the links with directories would overlap Mesa's element. No file name clashes with Mesa's (`50_mesa.json`, `nouveau_icd.x86_64.json` and the rest). Done this way in `nvidia/userspace.bst` (section 8.10), with one difference: the EGL platform files go in `/usr/share/egl/egl_external_platform.d`, where Nvidia's EGL looks by default; `GL/egl/egl_external_platform.d` is searched only through an environment variable freedesktop-sdk sets inside Flatpak |
| glvnd libraries and the OpenCL loader | **Conflict.** Nvidia's package carries its own `libGL`, `libEGL`, `libGLX`, `libGLdispatch`, `libOpenGL` and `libOpenCL`. freedesktop-sdk ships libglvnd's (seen: `libEGL.so.1`, `libGLX.so.0`) | Do not install Nvidia's copies. Use freedesktop-sdk's glvnd, which loads Nvidia's vendor libraries |
| VDPAU | `GL/vdpau` is a link to Mesa's `default/vdpau` (seen) | `libvdpau_nvidia` goes in that directory, as above |
| Suspend and resume | Nvidia's package has systemd units and a sleep hook (`nvidia-suspend`, `nvidia-resume`, a `systemd-suspend.service` drop-in). Release 620 turns on the kernel's suspend notifiers by default (`NVreg_UseKernelSuspendNotifiers=1`, Nvidia's changelog), which may make them unnecessary | To decide with the desktop and sleep work (D119); not in the lab proof |
| nouveau | Stays in both images. In the Nvidia image it is turned off for the cards the open driver supports. Mesa's Vulkan driver for nouveau stays installed and unused there | A modprobe rule generated from Nvidia's machine-readable list (`supported-gpus/supported-gpus.json`) |
| Firmware | New directory `nvidia/620.85.02/`. linux-firmware's `nvidia/<chip>/` files are nouveau's: the base image keeps them, and `rouge-nvidia`, which turns nouveau off, leaves them out (T1508), so the rule for older cards above would have to bring them back | No clash |
| Kernel command line, users and groups, the base's units | Unchanged | |
| The composefs digest and the UKI | Differ by definition | Sealed separately (section 8.3) |
| Other elements of the build | None depends on the Nvidia elements, so nothing else is rebuilt | |

### 8.10 `rouge-nvidia` as built (T052)

Branch `base/nvidia-image`, merged into `main` on 2026-12-17; first green image job in base run 49982847813 (x86_64, our kernel).

- **Elements.** `nvidia/stack.bst` holds Nvidia's driver as one unit: `nvidia/kernel-modules.bst`, `nvidia/userspace.bst`, and `nvidia/settings.bst`, which installs `/usr/lib/modprobe.d/50-rouge-nvidia.conf` (the stage 2 settings of section 10.4, unchanged: `nouveau` off, `nvidia_drm` and `nvidia_uvm` with `nvidia`, `modeset=1 fbdev=1`). `oci/nvidia/` composes the product image's stack plus `nvidia/stack.bst`, with the product image's exclusions, and builds the image with the same include as the other two: `VARIANT_ID=nvidia`, `PRETTY_NAME="Rouge (development, Nvidia)"`, no login of any kind. The lab's TEST image takes the same `nvidia/stack.bst`, so the lab and the product cannot drift apart; `test/nvidia-lab.bst` and its `50-rouge-lab-nvidia.conf` are gone.
- **What is built once and what twice.** The image job builds `oci/image.bst`, `oci/test/image.bst` and `oci/nvidia/image.bst` in one BuildStream invocation. Everything below the three images is built once; the Nvidia elements were already built for the TEST image. Per image: the compose with its integration commands, the OCI export and the cut into layers.
- **Checks in the image job.** `rouge-nvidia` gets every check the product image gets (lint, no test-only files, the D157 checks, its enabled units), plus: Nvidia's files present with the licence beside them (also in the TEST image), and `rouge` with none of Nvidia's files.
- **Sealing and tests (integrity job).** `rouge-nvidia` is sealed on its own with the product's throwaway keys; the digest check is part of sealing. The job checks that it signs the product's module count plus Nvidia's four, and that each Nvidia module carries a signature. It lints the sealed image, installs it on a disk, and test PN boots it under Secure Boot in the emulator, which has no Nvidia card: a login prompt, no automatic login, no line from Nvidia's modules on the console. Either image failing fails the run, so a run is only ever good for both. A hand rerun of the integrity job against an earlier base run without `rouge-nvidia` records PN as "no Nvidia image in this base run"; in a run called by `base.yml` with our kernel the image is required.
- **Measured** (run 49982847813, x86_64):

| | `rouge` | `rouge-nvidia` |
| --- | --- | --- |
| Uncompressed | 4,860 MB | 5,004 MB |
| Layers (layerkeep) | 94 | 96 |
| Components with a layer of their own | 37 | 39 (plus `nvidia/kernel-modules.bst` and `nvidia/userspace.bst`); none shares a bin for lack of budget |
| Compressed archive (zstd) | 1,895 MB | 1,971 MB |
| Enabled units | 82 | the same 82 |

- **Cost.** GitHub's Actions cache: nothing measurable. The cache of our elements stayed at 386 MB, the same as `main`'s, since the Nvidia elements were already in it and the images are not cached; only `nvidia/settings.bst` and `nvidia/stack.bst`, a few kilobytes, were added. The x86_64 image job took 4,660 s against 4,433 s for `main`'s run of the same day (both rebuilt the kernel), within the spread between runs. The run's workflow artifacts grow by `rouge-nvidia`'s archive, 1.97 GB kept 5 days, uploaded apart (`image-nvidia-x86_64`) so that only the integrity job downloads it. Peak disk use of the image job: 82 GB against 77 GB.
- **Graphics user-space** (added for the graphics tests of T069; section 2 estimated 245 MB). From Nvidia's package, unmodified, each file compared with the package's, under `/usr/lib/x86_64-linux-gnu`:
  - **EGL and OpenGL ES** through freedesktop-sdk's glvnd: `libEGL_nvidia`, `libGLESv2_nvidia`, `libGLESv1_CM_nvidia` with their soname links, and the cores they load (`libnvidia-eglcore`, `-glsi`, `-gpucomp`, `-tls`). The EGL vendor file `10_nvidia.json` in `GL/default/share/glvnd/egl_vendor.d`, which `GL/glvnd` links to. Nvidia's own `libEGL`, `libGLES*`, `libGL`, `libGLX` and `libOpenGL` are not installed (section 8.9).
  - **GBM:** `libnvidia-allocator`, and the backend `nvidia-drm_gbm.so`, a link to it, in `GL/default/lib/gbm`, which `GL/lib/gbm`, Mesa's GBM backend directory, links to. The EGL platforms for GBM and Wayland (`libnvidia-egl-gbm`, `libnvidia-egl-wayland`, `libnvidia-egl-wayland2`) with their files `15_nvidia_gbm.json`, `10_nvidia_wayland.json`, `09_nvidia_wayland2.json` in `/usr/share/egl/egl_external_platform.d`.
  - **Vulkan:** the ICD file `nvidia_icd.json` in `GL/default/lib/vulkan/icd.d`, found by freedesktop-sdk's loader through `GL/vulkan/icd.d`. Nvidia's Vulkan driver is `libGLX_nvidia`, so that library is installed (with `libnvidia-glcore`, `-glvkspirv`, and `-rtcore` for ray tracing) though GLX itself is not set up; it needs `libX11` and `libXext`, which the image has. Nvidia's Vulkan layers file is left out: one of its two layers needs CUDA.
  - Nvidia's application profiles in `/usr/share/nvidia`.
  - **Computing and video** (T1562, for containers that ask for the card, [spec 37](37-containers.md)): `libcuda`, `libnvidia-ptxjitcompiler`, `libnvidia-nvvm` and `-nvvm70`, `libnvcuvid`, `libnvidia-encode`, `libnvidia-opticalflow`, unmodified; 274 MB uncompressed. Measured (base run 51853282473 against `main`'s 51810335045, x86_64): `rouge-nvidia` went from 3,844 MB to 4,118 MB uncompressed and from 1,358 MB to 1,417 MB compressed (zstd), still 97 layers; `rouge` grew by 10 kB. The list of what a container is given, `/usr/share/rouge/gpu/nvidia.mounts`, is written by the same element, which fails when a library it installs is not in it.
  - **Not included:** the GLX vendor setup, the X driver, the X11 EGL platforms, OpenCL, OptiX, DLSS/NGX, the CUDA debugger, Tile IR's compiler (`libnvidia-tileiras`), `libnvidia-pkcs11` (Confidential Computing), VDPAU, Vulkan SC, `nvidia-settings`.
  - **Checked in CI:** the image job lists the loaders' directories and makes the dynamic linker resolve each Nvidia graphics library inside the image (`ld.so --list`), in `rouge-nvidia` and the TEST image. **Not checked:** anything that needs the card: that EGL finds the platform files at that path outside Flatpak, rendering, Vulkan enumeration (T069's tests on the lab machine).
  - **Measured** (base run 50008734820, x86_64): `rouge-nvidia` is 5,255 MB uncompressed (250 MB more than without the graphics files), 2,055 MB compressed (84 MB more), 99 layers with 40 components on a layer of their own, none sharing a bin for lack of budget; `rouge` is unchanged (4,860 MB, 94 layers). The TEST image grows by the same amount. Every Nvidia graphics library resolved inside both images.
- **Time in a run** (base run 50008734820 against `main`'s 50008435163 of the same day): the `boot` group of the integrity tests, which now seals, installs and boots `rouge-nvidia` (test PN), took 2,377 s against 1,957 s, and stays the longest of the three groups (the others took 1,745 s and 1,982 s). The image job's time cannot be compared from these runs: both of this branch's runs rebuilt the kernel (about an hour), because a failed run had saved an empty kernel cache entry for the branch (202 bytes), which the branch's later runs found before `main`'s. A run on `main` restores `main`'s entry, so the merge does not carry that cost.
- **Not built:** publishing to a registry (the base image has none yet either; section 8.7's "published under the same version tag" waits for it), the cross-image update test of section 8.7, and the choice of image at install (section 8.4).

## 9. Nvidia's licence terms

The userspace files and GSP firmware are covered by the "NVIDIA Driver License Agreement", shipped in the package as `LICENSE`. It is identical to `license.txt` on Nvidia's download server for 620.85.02 ([license.txt](https://download.nvidia.com/XFree86/Linux-x86_64/620.85.02/license.txt)). The terms that bear on us:

- **1.1(d):** distribution is allowed "for use with operating system kernels distributed under the terms of an OSI-approved open source license", provided "(i) the binary files thereof are not modified in any way (except for uncompressing of compressed files) and (ii) this Agreement is provided to each SOFTWARE recipient."
- **2.1:** use only with Nvidia hardware, and firmware only in Nvidia platforms.
- **2.3, 2.4:** no modified binaries, and no distribution of modified header files. For us: no stripping or patching of Nvidia's binaries.
- **2.7:** no selling, renting or sublicensing beyond what the agreement grants.
- **2.8:** GeForce software is licensed for GeForce hardware the user owns, and "not licensed for datacenter deployment".
- **7:** the licence ends automatically on breach. Distributions made before then are not affected.

The kernel modules are built from Nvidia's open-source repository, dual-licensed MIT and GPL-2.0 ([open-gpu-kernel-modules](https://github.com/NVIDIA/open-gpu-kernel-modules)). They carry none of these terms.

**What the lab proof did.** Two tags of the public lab package `ghcr.io/rougeos/rouge-lab`, built from `base/nvidia` (`05c0bb6…` and `3ce772d…`), contain `nvidia-smi`, `libnvidia-ml` and the GSP firmware:

- unmodified, each checked against Nvidia's package at build time;
- with the agreement at `/usr/share/licenses/nvidia-driver/LICENSE`.

That follows 1.1(d) as an agent read it (not legal advice). It was the first time Nvidia's files appeared in something we publish, so it was put to the owner (Q135), and until the answer pushes to `base/nvidia` built and tested but published no image. The owner answered on 2026-12-16 ([D156](../decisions/D156-nvidia-files-in-published-images.md)): the images we publish may carry Nvidia's files, unmodified and with the licence. That covers the two tags above and the lab image built from `main` (section 10.6). The image job checks, on every build, that the licence is in the TEST image beside Nvidia's files, and that the product image has none of them.

Whether the product ships Nvidia's files to everyone (7.1) or to Nvidia users only (7.2) was settled by D142: Nvidia users only, in the Nvidia image.

## 10. The lab proof: Nvidia's driver on Station01

For this first proof the driver went into the lab's TEST image only (x86_64, our kernel). The product image is unchanged.

### 10.1 What was built

| Element | What it does |
| --- | --- |
| `nvidia/kernel-modules.bst` | Builds Nvidia's open kernel modules, release 620.85.02 (2026-12-02, the newest non-beta release on Nvidia's server that day), from Nvidia's source repository at the release tag. It runs against our kernel's own source, configuration and `Module.symvers`. It installs `nvidia`, `nvidia-modeset`, `nvidia-drm` and `nvidia-uvm` unsigned under `/usr/lib/modules/<version>/extra/`, debug information stripped as the kernel's own modules are. The build stops if any of these is true: re-applying the kernel's configuration changes it (toolchain drift); the kernel release differs; a module's `vermagic` differs from the kernel's modules'; or `depmod` finds a symbol neither the kernel nor a module of the image exports. An integration command reruns `depmod` in the composed image |
| `nvidia/userspace.bst` | From Nvidia's package for the same release: the GSP firmware (`/usr/lib/firmware/nvidia/620.85.02/`), `nvidia-smi`, `libnvidia-ml`, and the licence. Nothing is stripped or changed; each file is compared with the package's |
| `test/nvidia-lab.bst` | Pulls in the two above and installs `/usr/lib/modprobe.d/50-rouge-lab-nvidia.conf` |
| `kernel/linux.bst` (changed) | Also installs `Module.symvers` beside the relink kit, outside the image. Nvidia's build refuses to run without it, and its configuration tests read it to learn which symbols the kernel exports |

**Release 620.85.02 and the RTX 5080.** Nvidia's README for this release lists the GeForce RTX 5080 (device `2C02`) among supported GPUs, and says that Blackwell and later are supported by the open kernel modules only.

**Signing.** Nothing new: the sealing step (`os/tools/seal-image`) signs every `.ko` under the kernel's module directory, and the Nvidia modules are among them. The job `dev-seal` seals with the development module key (D133), like every other lab image.

**Two-stage modprobe setting.**

- **Stage 1**, the first image put on the machine: `nouveau` and all four Nvidia modules are blacklisted. Nothing Nvidia loads at boot, so a bad module cannot stop the machine from starting, and the console stays on the firmware framebuffer (`simpledrm`). A blacklist stops only automatic loading; `modprobe` by name still works. `nvidia_drm` gets `modeset=1 fbdev=1`.
- **Stage 2**, after hand-loading works: the Nvidia modules load automatically, and `nouveau` stays off.

### 10.2 The way back on the machine

The rules of the brief and of `lab/README.md` were followed.

- Before each restart, the three firmware settings `AcPwrRcvry`, `DeepSleepCtrl` and `WakeOnLan` were read from the running OS.
- The power was never cut automatically. `lab/update.sh` was run with `LAB_POWER_CYCLE` pointing to a command that takes a screenshot and stops, so that a screenshot is looked at before any decision to cut the power.

The way back at each step:

- **Hand-loading in stage 1.** If the machine hangs after `modprobe`: take a screenshot. If it shows a hung OS, not a firmware screen, cycle the plug. The firmware starts the default entry, the same stage-1 image, where nothing Nvidia loads at boot. Nothing about that way back depends on Nvidia's modules.
- **Updating to a new image.** `lab/update.sh` keeps the running image as systemd-boot's default and gives the new one a single one-shot boot. Its failure path was tested in QEMU by another agent (an image whose start hangs, and one that cannot mount its root): the previous image came back both times. It does not cover an image that starts, answers, and fails later, because the script then makes the new image the default. A driver loaded at boot can fail that way. So stage 2 was not installed with `lab/update.sh`: the same steps were run by hand, and the stage-1 image stayed the default until the console and SSH had stayed up for several minutes on stage 2.

### 10.3 Results on the machine, stage 1

Station01 was updated from the lab image of `main` to the stage-1 image in 48 seconds of restart (2.6 GB downloaded). Then, over SSH, with the outputs kept in the lab's results folder (not tracked):

| Check | Result |
| --- | --- |
| Nothing loaded at boot | No `nvidia` or `nouveau` module; console on `simpledrm`; kernel not tainted |
| The modules as built | `vermagic 7.3.8 SMP preempt mod_unload`, signed with the lab module key (sha512), version 620.85.02; kernel in lockdown `integrity` with `sig_enforce` on |
| `modprobe nvidia`, then `nvidia_modeset`, `nvidia_drm`, `nvidia_uvm` | All loaded. The only taint is the out-of-tree flag (4096). No errors in the kernel log |
| The card | `01:00.0`, `10de:2c02`, bound to `nvidia`; `/proc/driver/nvidia/gpus`: NVIDIA GeForce RTX 5080, GPU firmware 620.85.02 |
| GSP firmware | Running: `nvidia-smi -q` reports GSP firmware version 620.85.02 |
| KMS/DRM | `/dev/dri/card1` and `renderD128`; connectors DP-1 to DP-3 and HDMI-A-1, HDMI connected at 2560x1440; `nvidia_drm` `modeset=Y`, `fbdev=Y` |
| Console | `fbcon` moved to `nvidia-drmdrmfb` (320x90 text); the screen stayed readable through the KVM |
| `nvidia-smi` | Driver 620.85.02, RTX 5080, 16303 MiB, 27 °C, 15 W, P8 |
| Initramfs | No Nvidia module or firmware in it; the lab's modprobe file is in it (see below). The kernel in the UKI is byte-identical to `main`'s |

Found on the way:

- **Reproducible after a fix.** As first built, Nvidia's modules embedded the build time, user and host (`Release Build (@buildbox) Tue Dec 15 11:55:24 UTC 2026`), written by Nvidia's `utils.mk` into each module's identification string. `nvidia/kernel-modules.bst` now gives them the kernel's fixed values (`NV_BUILD_USER`, `NV_BUILD_HOST`, `DATE`), and the string reads `Release Build (rouge@rouge) Thu Nov 10 15:00:00 UTC 2011`. The repro workflow (two builds from scratch on two runners, CI run 49693921007) found both builds identical: every element including `nvidia/kernel-modules.bst` and `nvidia/userspace.bst`, the TEST image with them, and, sealed with one set of test keys, the same composefs digest, initramfs and UKI. No other variable input showed up in Nvidia's build. The repro workflow checks out each artifact without running its integration commands (Nvidia's `depmod` needs a shell the artifact alone does not have), and its build jobs were given 330 minutes: on hosted runners with the older CPU, a build with Nvidia's elements passed the earlier 240.
- **Device nodes (T234).** The driver registers its character devices but creates no nodes. Nvidia's libraries make them only as root, and the image has no `nvidia-modprobe`, so a signed-in user's compositor found no card. A udev rule of ours, `60-rouge-nvidia.rules`, runs `/usr/libexec/rouge/nvidia-device-nodes` when `nvidia`, `nvidia_modeset` or `nvidia_uvm` loads, when a card binds to `nvidia`, and when the card's DRM nodes are added. The program makes `nvidiactl`, `nvidiaN`, `nvidia-modeset`, `nvidia-uvm` and `nvidia-uvm-tools` as `nvidia-modprobe` would, with the driver's owner and mode: by default `root:root 0666`, so any local user can open them. That is Nvidia's default and a known width: `uaccess` cannot apply to nodes udev does not manage, and a narrower choice (a group, through the driver's own `NVreg_DeviceFile*` settings, which the program follows) has not been shown to work for a compositor, a Flatpak app and a container. Only in the Nvidia images; Nvidia's files are unchanged. Tested without a card by `os/tests/nvidia-device-nodes.sh` in lint. On the lab desktop (RTX 5080, 2026-12-19), with the rule and program loaded by hand: each of the three events made the five nodes, and a user's session then started the compositor on the card ("GL Renderer: NVIDIA GeForce RTX 5080") with an EGL and a Vulkan client at 60 frames a second. Not yet seen: the order at a real start, a driver reload, a resume.
- **The image's size.** The lab image grew by 144 MB uncompressed: about 36 MB of modules, 103 MB of GSP firmware, 4.4 MB of `nvidia-smi` and `libnvidia-ml`.
- **Build cost.** On a hosted runner, `nvidia/kernel-modules.bst` takes 4 minutes, `nvidia/userspace.bst` 7 seconds. The kernel itself was rebuilt once, for `Module.symvers`.
- **Signing count.** The lab seal signed 2179 modules, against 2175 in `main`'s lab image.

- **The initramfs's bytes.** Its hash differs between `main`'s lab image, stage 1 and stage 2, while sealing the same image twice gives the same bytes. Explained: the initramfs is three concatenated archives, the third compressed with zstd. dracut copies the image's modprobe settings into that third one. Between stage 1 and stage 2 its 1291 entries are identical in name, order and header except `usr/lib/modprobe.d/50-rouge-lab-nvidia.conf`, the only file that changed; `main`'s image does not have that file at all. A first check, made on the machine, read only the two uncompressed archives, and wrongly found the files identical. The second check was made on the two lab disk images from CI, off the machine.

### 10.4 Results on the machine, stage 2

Stage 2 changes only the modprobe settings: `softdep nvidia post: nvidia_drm nvidia_uvm`, `nouveau` still blacklisted, the same `nvidia_drm` options. On a machine without an Nvidia card nothing of it loads. In CI, the emulator's integrity and update tests seal and boot the same TEST image, Nvidia's modules included, and passed (run 49542862931).

It was not installed with `lab/update.sh`, for the reason in section 10.2. The same steps were run by hand: stage, one trial boot, stage 1 kept as the default. Then:

| Check | Result |
| --- | --- |
| Boot | Up and answering over SSH 54 s after the restart command; 21 s from firmware to `graphical.target` |
| Loading at boot | udev loaded `nvidia` for the card 3 s after the kernel started, and with it `nvidia-modeset`, `nvidia-drm` and `nvidia-uvm`. `nouveau` did not load |
| Console | `simpledrm` first, then `fbcon` on `nvidia-drmdrmfb`. The console stayed usable: the lab's SSH key was typed in through the KVM, as after every boot |
| The card, DRM, `nvidia-smi` | As in stage 1 |
| Over 11 minutes | `running`, no driver errors, 28 °C, 14 W, P8. Then stage 2 was made the default |

### 10.5 Not tested

- Anything that needs a desktop: Wayland on the Nvidia GPU (the GBM, EGL and Vulkan libraries are not in the lab image), rendering, video decoding, CUDA.
- Sleep and resume, and hibernation.
- A second monitor, DisplayPort, and hot-plugging.
- Unloading the modules, and moving the GPU between drivers.
- Secure Boot enforcing on the machine (it is off on Station01); in the emulator, CI's integrity tests cover signed modules generally, not Nvidia's.
- aarch64: Nvidia's open modules exist for it, but nothing was built.

### 10.6 The lab image built from `main`

With D156, the branch was merged into `main` with the proof as it ended, stage 2. The job `dev-seal` of `base.yml`, which runs on `main`, seals the x86_64 TEST image with the development keys and publishes it as `ghcr.io/rougeos/rouge-lab:<commit>` and `:lab`. Beside everything the TEST image already had, it carries:

| What | Where | From |
| --- | --- | --- |
| Nvidia's open kernel modules 620.85.02, built against our kernel, signed by the sealing step with the lab module key | `/usr/lib/modules/<version>/extra/nvidia{,-modeset,-drm,-uvm}.ko`; listed in the module index by `depmod` when the image is composed | `nvidia/kernel-modules.bst` |
| The modules' licence (MIT/GPL-2.0) | `/usr/share/licenses/nvidia-open-gpu-kernel-modules/COPYING` | the same |
| GSP firmware | `/usr/lib/firmware/nvidia/620.85.02/` (`gsp_ga10x.bin`, `gsp_tu10x.bin`, `ucodes_ga10x.bin`, `ucodes_tu10x.bin`) | `nvidia/userspace.bst`, unmodified |
| `nvidia-smi` and the library it needs | `/usr/bin/nvidia-smi`, `/usr/lib/x86_64-linux-gnu/libnvidia-ml.so.620.85.02` (and `.so.1`) | the same, unmodified |
| Nvidia's licence | `/usr/share/licenses/nvidia-driver/LICENSE` | the same |
| The stage 2 modprobe settings | `/usr/lib/modprobe.d/50-rouge-lab-nvidia.conf`, also copied into the initramfs by dracut. From `base/nvidia-image` on, the same settings as `50-rouge-nvidia.conf`, from `nvidia/settings.bst` (section 8.10) | `test/nvidia-lab.bst`, then `nvidia/stack.bst` |

Nothing else of Nvidia's: no GL, EGL, Vulkan or GBM libraries, no udev rules, no suspend units (section 10.5). From `base/nvidia-image` on, the graphics libraries of section 8.10 are in the TEST image too, through `nvidia/stack.bst`. The product image `rouge` carries none of it; the image job fails if it does. aarch64 images and images built with freedesktop-sdk's kernel carry none of it either.

**How the card ends up on Nvidia's driver.** At boot udev asks for the card's PCI alias. Both `nvidia` and `nouveau` match an RTX 5080; `nouveau` is blacklisted by the modprobe file, so only `nvidia` loads. Its `softdep` brings `nvidia_drm` and `nvidia_uvm`, and `nvidia_drm` brings `nvidia_modeset`. With `modeset=1 fbdev=1`, the console moves from `simpledrm` to `nvidia-drmdrmfb`. That is what was seen in stage 2 (section 10.4). On a machine without an Nvidia card nothing of it loads, and on a card the open modules do not support, `nvidia` refuses the card and the screen stays on the firmware framebuffer (`nouveau` is still blacklisted).

**Going back to `nouveau`, for a comparison.** `/etc` is in memory (spec 08 section 7.2), so the setting cannot be changed on the machine across a restart; the way back is an image without it. The lab image of `main`'s last commit before the merge differs from the first one after it only by what this section lists (and the files generated from it: the module index, the linker cache, the initramfs). From the Mac, one command:

    lab/update.sh ghcr.io/rougeos/rouge-lab:<last main commit before the merge>

That goes through `lab/update.sh`'s one-shot trial and its way back. If the machine came from that image by `lab/update.sh`, it is also bootc's rollback entry, and `lab/ssh.sh 'bootc rollback && systemctl reboot'` returns to it. To come back to Nvidia: `lab/update.sh` (the `lab` tag). Unloading the modules on the running machine and loading `nouveau` by hand is not tested (section 10.5) and is not the way back.

**The product's Nvidia image** of D142, `rouge-nvidia`, is built on `main` since the merge of `base/nvidia-image` on 2026-12-17 (section 8.10).

### 10.7 Graphics on the lab desktop, both drivers (2026-12-17, task T069)

The first accelerated pictures from our OS on a real screen. The lab desktop (RTX 5080, one 2560x1440 screen on HDMI) ran the same test twice, from our TEST image updated through bootc: once on the open-source driver and once on Nvidia's. The test tools are in the TEST image only: Smithay's example compositor `anvil` (DRM, GBM and OpenGL ES, no XWayland), a small client of ours with one mode per drawing interface, `kmscube`, and a switch that chooses the driver at the next start by one file under the machine area. Each run took under two minutes of machine time. Screenshots were read through the KVM.

| | Open-source driver (nouveau in the kernel, Mesa 26.2.8) | Nvidia's driver (620.85.02, open kernel modules) |
| --- | --- | --- |
| The compositor draws with | OpenGL ES 3.2 by zink, on Mesa's Vulkan driver for the card (NVK) | Nvidia's OpenGL ES 3.2, through GBM |
| Client on shared memory, alone, 8 s | 476 frames | 480 frames |
| Client on OpenGL ES (EGL on Wayland), alone | 480 frames | 482 frames |
| Client on Vulkan, alone | 483 frames (NVK) | 483 frames (Nvidia's Vulkan 1.4) |
| Client on wgpu with Vulkan, alone | 482 frames | 483 frames |
| Client on wgpu with OpenGL, alone | 480 frames | **no adapter found** ("gl not compatible with provided surface") |
| The four together, 12 s | 720 to 724 frames each | 719 to 721 frames each |
| Scale 1.5 (wgpu and OpenGL ES clients) | 482 and 481 frames, buffers 720x450 | 482 and 482 frames, buffers 720x450 |
| How the GPU clients' pictures reach the compositor | dmabuf | dmabuf |
| `kmscube`, no compositor | 599 frames at 60 a second | **refused** with the old mode-setting call; starts with atomic mode setting, picture not confirmed |
| Errors in the compositor's and the kernel's logs | none | none |

Every frame count is the screen's 60 a second. What it settles:

- **A Vulkan program on an OpenGL ES compositor works on both drivers,** with its buffers shared as dmabuf and not copied. This was the combination in doubt on Nvidia's driver, and it is the one the desktop will use: a Smithay compositor drawing with OpenGL ES, apps drawing with wgpu on Vulkan.
- **Nvidia's graphics files are found where the image puts them** (section 8.9): the GBM backend, the EGL vendor file, the EGL platforms for GBM and Wayland, and the Vulkan driver file. Nothing had to be set in the environment.
- **The open-source driver gives a full desktop path on this card today** (NVK with zink), so the base image `rouge` is usable on a recent Nvidia card without Nvidia's driver, at least for the compositor and these clients. Performance under load was not measured.
- **Fractional scale works on both.**

What did not work, on Nvidia's driver only, and neither is in the compositor's path:

- wgpu forced onto its OpenGL backend finds no adapter. wgpu's default on Linux is Vulkan, which works. Not investigated further; it matters only if an app or the framework falls back to OpenGL on an Nvidia machine.
- `kmscube` uses the old mode-setting call by default, which Nvidia's driver refuses. Compositors use atomic mode setting, as `anvil` does.

Not tested: input devices, more than one screen, variable refresh and HDR, sleep and wake with a compositor running, load and frame timing, video decoding, XWayland, the desktop's own compositor (the next step, D167 and task T074), and any of this on the integrated Intel graphics or on aarch64.

In a VM without a graphics card the same tools run on Mesa's software drivers (llvmpipe and lavapipe), and that run is a test in every build since 2026-12-18 (G1, with the driver switch as G2, in the integrity suite's group "graphics"; first green on run 50189100761).

## 11. Hardware variants that replace the kernel (D177, T243)

Sections 6 to 8 describe a variant that only adds files, as Nvidia's does. A machine family that brings its own kernel is built in another form, decided in [D177](../decisions/D177-hardware-variants-in-our-tree.md):

- a value of the build option `variant` (default `generic`), which chooses the kernel under `rouge/system.bst`, `rouge/firmware.bst` and the sealing tools, and adds the variant's own stack;
- its element files in `os/elements/variants/<name>/` and `os/files/variants/<name>/`, its sources in its own project by pinned ref;
- built by our workflow in a job of its own (started by hand today), checked by `os/tools/variant-check` against the generic image's map of files and owners, checked by `os/tools/kernel-check` against what our user space needs from a kernel, and sealed by the unchanged `os/tools/seal-image`.

The worked example is `pages16k`: our kernel's recipe with 16 KiB pages. It was built, checked, sealed and started under a Mac's hypervisor on 2026-12-19 (kernel `7.3.8-pages16k`, page size 16384, no failed unit, the machine area open, the root with verity required, lockdown and module signatures enforced). The guide for a project that brings a variant is [os/docs/hardware-variant.md](../os/docs/hardware-variant.md), which also lists what is not built yet: builds on push, publishing, a variant's own initramfs driver list, and the seams a machine without a TPM or without UEFI Secure Boot needs.

**Decided since (D186, the owner, 2026-12-21):** the Mac project's kernel tree and patches may be made public; its coordinator owns its folders here and the base system's coordinator merges them when the variant's build is green; the installer may take Apple's firmware from the Mac's own macOS partition at install time, never redistributed by us; a variant image is sealed with the product's keys.

**Decided since (D193, the owner, 2026-12-21):** the Mac hardware work lives in this repository, in `hardware/apple/`, owned by its coordinator (board area `mac`, decisions D300 to D399); its kernel is built from a fork of our own of the third-party Apple Silicon kernel tree, with our patches as commits there, pinned by commit and rebased from time to time, each time as a task (D195, the owner the same day: that tree differs from the upstream kernel by 55 MB, too much to vendor as patch files, so the first answer, patches in a GPL folder here, was replaced; this repository holds no GPL folder); its notes on Apple's interfaces are kept in a private repository and never in a public one. The variant's element files stay under `os/elements/variants/` and `os/files/variants/`.

**Decided since (D187, the owner, 2026-12-21):** two arm64 kernels, ours (4 KiB pages) for arm64 machines in general, laptops that are not Macs among them, and the Mac project's (16 KiB pages, Apple's drivers) for Macs; a Mac image for development may be published once the Mac project's own tests show it starts; for the graphics library, a newer version for everyone is preferred to a copy for the Mac alone, when one is needed.

**Open:** how a start on Apple hardware is checked automatically (Q173: the build service's Apple Silicon runners cannot do it); the Nvidia image in this form.
