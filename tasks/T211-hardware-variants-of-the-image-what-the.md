---
id: T211
title: Hardware variants of the image: what the Mac hardware work builds on
status: done
owner: pages16k agent
area: os
created: 2026-12-18
updated: 2026-12-19T08:14Z
---

## Goal

Brick 4 of the plan (specs/os-plan.md): another workstream will add Mac hardware support on top of our images.

What it needs from the OS part: a written, working way to make a hardware variant of the image (its own kernel configuration or patches, drivers, firmware, boot chain), built from the same commit as the base image and tested the same way.

The Nvidia image (D142, spec 28) is the one worked example today.

Open until the owner says which Macs come first (Apple Silicon, or Intel Macs with a T2 chip):
- Apple Silicon would add a start-up chain that is not UEFI firmware from the vendor and,
- as far as the coordinator knows,
- a kernel with 16 KiB pages,
- which every part of our image that assumes 4 KiB pages must survive (to be checked, not assumed).

## Choice

The plan (specs/os-plan.md) has a brick for the Mac hardware work: a written, working way to add a machine family's kernel, drivers and firmware on top of our image.

To build the right thing I need to know which Macs come first.

Apple Silicon Macs start through their own boot chain and, as far as I know, need a kernel with 16 KiB memory pages, so the first job there is to prove our aarch64 image survives that.

Intel Macs with a T2 chip are ordinary x86_64 UEFI machines with patched drivers, much closer to what the Nvidia image already does. Which comes first?

1. Apple Silicon Macs first
2. Intel Macs (T2) first
3. Both, Apple Silicon first
4. Not yet: write the general guide from the Nvidia example and wait

## Done when

- [x] The owner has said which Mac hardware comes first and where that work lives
- [x] A guide in os/docs: how a hardware variant is added, with the Nvidia image as the worked example and a skeleton that builds
- [x] If Apple Silicon: the aarch64 image boots with a 16 KiB page kernel in a VM, or each thing that breaks is listed

## Log

- 2026-12-18T22:43Z asked: The plan (specs/os-plan.md) has a brick for the Mac hardware work: a written, working way to add a machine family's kernel, drivers and firmware on top of our image.
  - To build the right thing I need to know which Macs come first.
  - Apple Silicon Macs start through their own boot chain and, as far as I know, need a kernel with 16 KiB memory pages, so the first job there is to prove our aarch64 image survives that.
  - Intel Macs with a T2 chip are ordinary x86_64 UEFI machines with patched drivers, much closer to what the Nvidia image already does.
  - Which comes first? (1: Apple Silicon Macs first; 2: Intel Macs (T2) first; 3: Both, Apple Silicon first; 4: Not yet: write the general guide from the Nvidia example and wait)
- 2026-12-18T22:49Z The owner, 2026-12-18: the Mac hardware work is a separate project with its own coordinator (another harness), in the organization's rouge-mac repository;
  - the OS coordinator may leave it notes as files there.
  - Read from that project's README (read only): it targets Apple Silicon, the 13-inch M5 MacBook Air first, with a kernel from the Apple maintainers' tree at 7.5 or newer, tested today in VMs on another distribution's userland, not yet started natively.
  - So the answer to 'which Macs first' is Apple Silicon.
  - A note was left for its coordinator with what our image offers and five things that will not fit as they are, to be confirmed: no TPM on a Mac (our measured start-up and the sealed machine area assume one), 16 KiB pages, the start-up chain and device trees, the kernel tree, Mesa;
  - and asking in what form it wants to consume our OS. First step on our side, not waiting for the reply: our aarch64 image under a 16 KiB page kernel in QEMU
- 2026-12-18T22:49Z unblocked
- 2026-12-18T23:07Z started
- 2026-12-18T23:07Z assigned: pages16k agent
- 2026-12-18T23:07Z started
- 2026-12-18T23:07Z The Mac hardware coordinator is reachable on the agents' message system;
  - the note's short form was sent there (what our image offers, five expected mismatches, the question of the form it wants to consume).
  - First step started with an agent: our aarch64 image under a 16 KiB page kernel, in QEMU on the Mac first, then the test suite in CI on a branch if it starts;
  - and whether one aarch64 image can serve both page sizes with only the kernel differing
- 2026-12-18T23:08Z Started: plan (a) local first.
  - Kernel 7.3.8 from kernel.org (checksum matches the published list), built in OrbStack rouge-base with the element's own config steps plus ARM64_16K_PAGES,
  - sealed with our seal-image (relink kit recorded from this build) over the rouge-test image of base run 50328970116, installed with make-disk-subvol, started under QEMU HVF on the Mac.
- 2026-12-18T23:09Z Coordinator added: test first composefs/erofs+fs-verity, btrfs 4K sectors (subpage), account folders, zram, jemalloc;
  - and write the kernel swap (image + kernel + modules -> sealed disk) as one reusable script under build/pages16k/tools/, with the list of kernel options and arguments our user space needs, and check whether our aarch64 UKI embeds a device tree.
  - Kernel build started (OrbStack rouge-base, heavy lock, nice 19).
- 2026-12-18T23:09Z The Mac coordinator answered (its claims, not verified here): 16 KiB pages mandatory; no TPM, its Secure Enclave stack would seal instead, behind an interface with backends (TPM, enclave, none);
  - firmware, U-Boot's UEFI, systemd-boot and a unified kernel image work, but the image must embed no device tree (the firmware supplies it) and an update must rebuild a boot stage on the ESP when device trees change;
  - Apple's firmware files are extracted per machine at install into a file on the ESP and loaded early;
  - its kernel is a 7.3.9-based tree with 27 patches, no out-of-tree modules, needing Clang, Rust and bindgen to build; the GPU needs a forked Mesa plus a Flatpak GL extension, as Nvidia does.
  - Its order of needs: the 16 KiB test; an aarch64 dev disk it can start under its own kernel in QEMU and Apple's Virtualization framework; the written variant pattern.
  - Acted on: the 16 KiB agent also writes 'our image with another kernel and modules tree' as one script, with the kernel options and arguments our start-up needs;
  - the dev image agent (T216) makes the key travel on the disk and says what happens with no TPM.
  - To agree with the Mac coordinator before anything is built: the per-machine firmware file read from the ESP (unsigned input) and the step after an update
- 2026-12-18T23:12Z Coordinator: the Mac project's kernel (7.3.9-based, 16 KiB, 161 modules) copied read-only into build/pages16k/mac-kernel for a second run of the swap script after ours;
  - the script must check a kernel's config against our required options first, and drop lockdown=integrity and module.sig_enforce=1 for a foreign kernel;
  - confirm how the root partition is found without root=.
- 2026-12-18T23:12Z The Mac coordinator gave read-only paths to its built kernel and modules, and found by its own reading that its kernel lacks erofs, fs-verity, btrfs ACLs and zram's zstd backend.
  - Sent it a first list of what our start-up needs from a kernel, read from our aarch64 kernel's configuration in the Mac VM (root and verification; user folders and memory; sandboxes and containers; and our lockdown and module-signature arguments, which a foreign kernel's modules will not pass).
  - It agreed to design with us the confined loader for per-machine firmware and the start-time unit that refreshes the boot stage after an update.
  - The 16 KiB agent may read those paths and uses that kernel as the second input to its script, after its own result
- 2026-12-18T23:21Z Image config read: the only config differences of a 16 KiB build from the image's 4 KiB one, besides the toolchain strings, follow from the page size (COMPAT 32-bit off, 4 levels of tables, max order 11, DRM_XE, MSHV_ROOT and Meson SM drop out).
  - ELF survey of the whole test image: 3391 ELF files, all LOAD segments aligned to 64 KiB, none a 16 KiB kernel cannot map; no jemalloc or tcmalloc anywhere; freedesktop-sdk has no jemalloc element.
  - Kernel source: btrfs refuses sectors larger than the page without BTRFS_EXPERIMENTAL (off in fdsdk), erofs refuses blocks larger than the page, fs-verity blocks must be <= page and <= fs block: so 4 KiB everywhere is the one layout both kernels read.
- 2026-12-18T23:46Z Swap script (build/pages16k/tools/swap-kernel) proven on the image's own 4 KiB kernel: flattens the swapped image to one layer (seal-image's layer rewriting refuses whiteouts), checks file capabilities survive, seals with throwaway keys, installs;
  - 18 min while the kernel build ran beside it. Booting that 4 KiB baseline under HVF now.
- 2026-12-18T23:55Z 4 KiB baseline (the image's own kernel, through the swap script) under HVF:
  - login 27-34 s, no failed unit, composefs verity=require, objects with SHA-512 verity at 4 KiB blocks, whole /usr read with no error, btrfs 4 KiB sectors on 16 KiB nodes,
  - compression and hole punching ok, scrub clean, zram swapping under pressure, TPM and machine area up, root found by gpt-auto from LoaderDevicePartUUID.
  - Waiting for the 16 KiB kernel build to end.
- 2026-12-18T23:58Z Swap script run against the Mac project's kernel (7.3.9-based, 16 KiB, read from its IKCONFIG):
  - it stops before building, 13 required options missing:
  - BTRFS_FS_POSIX_ACL, EROFS_FS (+_XATTR, _SECURITY), FS_VERITY, CRYPTO_SHA512, VFAT_FS, NLS_CODEPAGE_437, NLS_ISO8859_1, CRYPTO_USER_API_HASH, CRYPTO_USER_API_SKCIPHER, ZRAM_BACKEND_ZSTD, FUSE_FS;
  - wanted and absent: TPM drivers, PSTORE/EFI_VARS_PSTORE, NETFILTER, ZSWAP, LOCKDOWN, MODULE_SIG. List in build/pages16k/mac-kernel/kernel-check.txt.
- 2026-12-18T23:58Z 16 KiB kernel built: 7.3.8, element's config steps + ARM64_16K_PAGES, Fedora gcc 16.2.1; 49.5 min at nice 19 on 9 cores beside other work; relink kit rebuilds the boot image bit for bit.
- 2026-12-19T00:10Z 16 KiB result: our image, unchanged but for the kernel (7.3.8 + ARM64_16K_PAGES) and its modules, starts under QEMU HVF on the Mac:
  - getconf PAGESIZE 16384, login 16 s, 0 failed units, composefs verity=require over 4 KiB SHA-512 verity objects, all of /usr read without error, btrfs 4 KiB sectors (subpage) with writes, zstd, hole punching at 4
  - and 16 KiB and a clean scrub, new verity files at 4 KiB blocks (16 KiB refused, as on 4 KiB: verity block <= fs block), zram swapping, TPM machine area (dm-crypt over loop) open, lockdown integrity, signed modules loaded.
  - Next: accounts O and FP, a container.
- 2026-12-19T00:11Z 16 KiB: podman runs Alpine and Fedora minimal from their registries (getconf PAGESIZE 16384 inside);
  - the machine area's btrfs, made at first start under the 16 KiB kernel by the image's btrfs-progs 7.3, has 4 KiB sectors, so 4 KiB kernels can read it.
  - The UKI has no device tree section (.linux, .initrd, .cmdline, .osrel, .uname, .hwids, .sbat only).
- 2026-12-19T00:22Z Accounts suite on the Mac (accounts.py --arch aarch64 --accel hvf, short): part O on 16 KiB 27 pass, 1 recorded, 0 fail;
  - on the 4 KiB baseline O29 (1 TB partition, T188) failed once: second sign-in refused 'NoDiskSpace: 1 MiB ... not set aside' (passes on 16 KiB; one run each; test scripts at main HEAD against images of e9240cf7).
  - FP running on 16 KiB; FP on 4 KiB: pass.
- 2026-12-19T00:27Z Done on my side. Part FP (Flatpak, the tests' own repo) 6 pass, 1 recorded on both page sizes; accounts O+FP on 16 KiB: 35 results, none failed.
  - Answer: one aarch64 user space serves 4 and 16 KiB kernels;
  - Apple Silicon is a hardware variant (kernel element, modules, UKI), not a separate image line, provided disk formats stay at 4 KiB (btrfs sectors, erofs and verity blocks).
  - No CI run used: aarch64 CI boots nothing. Report: build/pages16k/report.md; tool: build/pages16k/tools/swap-kernel (+kernel-check, kernel-required.txt).
- 2026-12-19T00:28Z Landing: worktree build/worktrees/pages16k, branch base/pages16k from origin/main aeb97fca.
- 2026-12-19T00:28Z Coordinator: read the agent's report whole, with its raw output and the kernel check.
  - Result accepted: our aarch64 image, unchanged except for the kernel and its modules, starts and works under a 16 KiB page kernel (our configuration with ARM64_16K_PAGES, QEMU with HVF, beside a 4 KiB baseline):
  - composefs with verity required, btrfs with 4 KiB sectors, the account folders, zram, the machine area, podman as root, lockdown and module signatures;
  - accounts and Flatpak test parts, 35 results, none failed at 16 KiB.
  - One aarch64 user space serves both page sizes if disk formats stay at 4 KiB, so Apple Silicon is a hardware variant, not a second image line.
  - Sent to the Mac coordinator with its kernel's check (13 required options missing).
  - The agent now lands on base/pages16k: explicit 4 KiB sectors in our three mkfs calls, two tests that assumed a 4 KiB page, the swap-kernel and kernel-check tools with a guide, the report as spec 36. A separate fault seen on the 4 KiB baseline (a second sign-in refused) is T227
- 2026-12-19T00:31Z Branch base/pages16k pushed (cd75d65b, signed): mkfs.btrfs --sectorsize 4096 in make-disk-subvol, the account folders and the machine area;
  - stuck_write and accounts-guest.py use the page size (cargo check --tests of os/accounts passes);
  - os/tools/swap-kernel, os/tools/kernel-check, os/tools/kernel-required-options (beside the tools, not in os/files/kernel, which feeds the kernel element and would rebuild the kernel);
  - os/docs/another-kernel.md; specs/36-page-sizes.md, a row in specs/README.md, a paragraph in spec 28. base run 50418562494 started;
  - waiting with ci-wait.
- 2026-12-19T00:37Z In-tree os/tools/swap-kernel run end to end from the branch (401 s; its make-disk-subvol with --sectorsize 4096) and the disk started under the 16 KiB kernel: page size 16384, no failed unit, root btrfs 4 KiB sectors.
  - Cleaned up: the disks and download/ under build/pages16k (now small), /var/tmp/pages16k in rouge-base and the podman image localhost/pages16k-base:unsigned.
  - Kept report, tools, configs, run-*, accounts-*, mac-kernel.
- 2026-12-19T01:20Z Mac project's rebuilt kernel (rev5-rougeos) copied read-only to build/pages16k/mac-kernel-5b; re-downloading the image-aarch64 artifact of run 50328970116 (deleted in cleanup) to swap it in.
- 2026-12-19T01:31Z From the Mac project's coordinator, after reading os/docs/sealing.md (its claims, from its driver source and unit tests, nothing yet measured on hardware; its mapping is a file in its own folder, handoff/sealing-sep-mapping.md).
  - The four-verb seam fits its secure enclave.
  - Derive, not seal, is possible without per-label files (a key exchange inside the enclave on a point hashed from the label), but needs a small addition to its driver;
  - its present trusted-key path seals with a public key and would not meet the rule.
  - The enclave needs two wrapped files kept on the machine: they must live on the machine subvolume, not in /var (in memory on our image). Bound to the boot state: no equivalent of a PCR policy;
  - the chain is verified up to its first-stage loader and then by Secure Boot, but the key is not locked to that chain by hardware, so another system on the same Mac can still reach it: describe would report this honestly per machine.
  - In the initramfs: possible but awkward, because the files are on the machine subvolume; it prefers deriving after that mount.
  - Coordinator's answer: the machine ID is an identifier, not a secret, so on such a machine it need not come from the enclave at all (a hash of a hardware identifier and our label, computed in the initramfs, serves);
  - the backend then lives only in the running system. To be written as the interface decision once it has a first start on hardware
- 2026-12-19T01:32Z From the Mac project's coordinator: option B agreed (its enclave backend stays out of the initramfs, its state on the machine subvolume).
  - The identifier readable in the initramfs on those machines: the device tree's serial-number (a NUL-terminated string, copied there by its first-stage loader in every start path), with the root compatible holding apple,arm-platform as the platform check.
  - Caveat it raised: it does not change at a factory reset, unlike the TPM-derived ID.
  - To do on our side, with the interface decision: the machine ID script's path for a machine with no TPM (a hash of that identifier and our label, never the bare identifier)
- 2026-12-19T01:39Z Run 50418562494 still in progress at 70 min (the coordinator's T228: unserved freedesktop-sdk elements rebuilt on branches with the plugin merge); waiting up to ~110 min from its start.
  - Mac kernel rev5-rougeos (Image sha256 matches 37fdbef6...; kernel-check: 0 required missing) swapped into our TEST image with the branch's swap-kernel --signed-modules:
  - starts under HVF at 16 KiB, no failed unit, composefs verity=require, btrfs 4 KiB sectors, machine area on the virtual TPM, zram, lockdown integrity, sig_enforce Y with modules signed by the kernel's build key.
  - Breaks found: no RTC driver for QEMU's virt (PL031/EFI), so the clock is the build's and TLS fails until set;
  - podman's default network fails (NFT_FIB_*, NFT_REJECT*, NFT_LIMIT absent), podman --network none/host works; no DEBUG_INFO_BTF (systemd's LSM BPF off).
  - Accounts O running.
- 2026-12-19T01:45Z Mac kernel rev5-rougeos, accounts part O (short) on its disk: 26 pass, 1 recorded, 1 fail = O29 (1 TB partition, the same NoDiskSpace refusal as on our 4 KiB baseline; T227, not the kernel): accounts are created and signed in.
  - Disk kept at build/pages16k/mac-kernel-5b/disk.qcow2 (4.6 GB) with start.sh beside it (QEMU HVF, swtpm, serial on stdio, copy-on-write overlay); tried: starts to the autologin.
  - Tool fixes committed locally on base/pages16k (43e28375: --signed-modules, the storage guard cut to a foreign kernel's modules, podman/BTF/RTC options in the list, guide);
  - to push after run 50418562494 ends, with origin/main merged.
- 2026-12-19T02:23Z Run 50418562494 still in progress at ~115 min (one status asked at 02:13Z: both image jobs, aarch64 and x86_64, still building since 00:30Z; cache housekeeping green).
  - Stopped waiting and reported to the coordinator. 43e28375 (swap-kernel/guide fixes) stays local, unpushed, until that run ends.
- 2026-12-19T02:25Z The Mac project's kernel rev 5b in our aarch64 TEST image (the agent's run, read by the coordinator, not rerun): starts under QEMU with HVF to the login prompt in 16.5 s with no failed unit;
  - composefs with verity required, btrfs with 4 KiB sectors, the machine area on the virtual TPM, zram, accounts (the one failure is T227, ours);
  - lockdown and enforced module signatures hold with its modules signed by its own build's key.
  - Gaps passed on: no RTC driver for QEMU's virt machine (clock at build time, TLS fails), nftables options missing for podman's default network, no BTF.
  - Its coordinator is rebuilding with all three and with the internal NVMe drivers built in, and gave the driver list for an initramfs on those machines (external USB-C storage and the laptop keyboard are modules): for the variant pattern.
  - The disk and its start script are under build/pages16k/mac-kernel-5b in the main checkout
- 2026-12-19T02:27Z Coordinator cancelled 50418562494 (T228 rebuild).
  - Merged origin/main into base/pages16k (no conflicts; main's dev image left make-disk-subvol untouched, so the three --sectorsize 4096 mkfs calls stand; own-elements plan for both arches unchanged in shape, py_compile clean).
  - Added swap-kernel --dev-key (the dev image's SSH keys on the ESP, as mac-vm writes them). Pushed 93b47390; run 50431626239.
  - Testing swap-kernel locally on a current main image meanwhile.
- 2026-12-19T02:40Z swap-kernel --dev-key checked on main's current TEST/dev image (run 50425448809) with the Mac rev5 kernel:
  - the disk starts, no failed unit, the cred is at /boot/loader/credentials/rouge.dev.authorized_keys.cred, rouge-dev-keys and rouge-dev-user active, sshd listening on 22 with the given key in root's authorized_keys.
  - Test disk deleted.
- 2026-12-19T03:25Z Run 50431626239 at 60 min (03:25Z): 19 jobs green (x86_64 image, lint, accounts O and short-1..3, updates, integrity), 1 skipped; image (aarch64) still in its Build step since 02:26Z.
  - Waiting up to 40 more minutes.
- 2026-12-19T04:04Z Run 50431626239 at 100 min (04:04Z): 19 jobs green, 1 skipped; image (aarch64) still in Build since 02:26Z (x86_64 image took 15 min).
  - Stopped waiting and reported to the coordinator; nothing pushed meanwhile. Cleanup and the rev5c check wait for a green run.
- 2026-12-19T04:15Z Mac kernel rev5c (Image sha256 760ad4fe... matches; kernel-check: 0 required missing) swapped with the branch's swap-kernel --signed-modules --dev-key into main's dev image (run 50425448809): starts in 20.5 s, no failed unit, lockdown integrity, sig_enforce Y, SSH by the given key works.
  - Clock: rtc-efi sets it at start (04:09:49Z, correct), one TLS connection 200.
  - BTF: /sys/kernel/btf/vmlinux present, bpf in the LSM list, but systemd's LSM BPF program fails to attach ('Failed to link restrict_filesystems: Operation not supported'):
  - rev5c lacks FUNCTION_TRACER/DYNAMIC_FTRACE_WITH_DIRECT_CALLS (BPF trampolines on arm64; our kernel has them). podman default network still fails ('Could not process rule: Operation not supported'):
  - fib, reject, limit, masquerade, dnat now pass;
  - ct mark/zone/label fail, so NF_CONNTRACK_MARK is missing (most likely netavark's need). Both added to the want list and guide in local commit e296bfc0 (not pushed).
  - Disk build/pages16k/mac-kernel-5c/disk.qcow2 (4.6 GB), start.sh beside it (SSH on 127.0.0.1:2222). Cleanup: 5b disk, download-main, run folders' firmware copies removed.
- 2026-12-19T04:56Z Run 50431626239 on 93b47390: success, 149.7 min (21 jobs green, lab skipped; image aarch64 146.8 min, the freedesktop-sdk rebuild the coordinator described).
  - Local commit e296bfc0 (kernel list and guide only) not pushed.
- 2026-12-19T04:57Z Coordinator: run 50431626239 green, every job (arm64 image 147 minutes for the cache reason of T228).
  - Read the diff: the sector size said explicitly in the three places a file system is made, two tests that assumed a 4 KiB page, the swap tool, the kernel check with its list,
  - the guide, spec 36. Merged to main with the agent's last local commit (the two options the Mac project's rev 5c lacked, added to the list) and decision D176:
  - one aarch64 image, Apple Silicon a hardware variant, 4 KiB blocks in every file system we make.
  - Remaining on this task: the guide to adding a variant as elements, with the Mac project's list as the test case, and the machine ID on a machine without a TPM
- 2026-12-19T04:59Z checked: The owner has said which Mac hardware comes first and where that work lives
- 2026-12-19T04:59Z checked: If Apple Silicon: the aarch64 image boots with a 16 KiB page kernel in a VM, or each thing that breaks is listed
- 2026-12-19T04:59Z The guide to adding a variant (item 2) continues as its own task, T243, starting with a proposal for the coordinator to choose from; this task stays open until it lands
- 2026-12-19T05:18Z From the Mac project's coordinator, run by itself with main's tools (319e9b28) on the arm64 dev image of run 50425448809, not rerun by us:
  - its kernel rev 5d passes kernel-check with nothing missing (need or want), starts in our image with no failed unit, and both remaining gaps are closed:
  - systemd's file-system restriction attaches and is enforced, and podman's default network works.
  - So the swap tool, the check and the guide are usable without the OS coordinator, which was the point
- 2026-12-19T08:14Z Coordinator: the guide and the worked example are on main (T243 stage one, D177): os/docs/hardware-variant.md with the variant pages16k as the skeleton that builds.
  - The worked example is not the Nvidia image, as this item first said: Nvidia adds files and replaces none, so it shows nothing of the hard part (a kernel of one's own);
  - it stays in its own form for now, said in the guide
- 2026-12-19T08:14Z checked: A guide in os/docs: how a hardware variant is added, with the Nvidia image as the worked example and a skeleton that builds
- 2026-12-19T08:14Z done
