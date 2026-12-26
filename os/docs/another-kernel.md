# Our image with another kernel

`os/tools/swap-kernel` puts a kernel that is not ours into one of our images and makes a disk you can start. It is for people who bring their own kernel: a hardware project, first the Mac hardware project. It answers one question: does our user space start and work on this kernel? The study behind it is [spec 36](../../specs/36-page-sizes.md).

## What it is, and what it is not

It is a way to try a kernel. You give it our image, a kernel and its modules. It checks the kernel's configuration, swaps the kernel in, makes the initramfs again with our dracut configuration, builds and signs the unified kernel image (UKI), and installs to a disk.

It is not a hardware variant build. A real variant is a BuildStream element, built from the same commit as the image, reproducible, sealed with real keys, and tested in CI ([spec 28](../../specs/28-hardware-profiles.md)). This tool does none of that:

- the kernel comes from wherever you built it;
- the image is flattened to one layer (sealing rewrites layers and cannot handle the files the swap deletes), so it is useless for testing updates;
- the keys are throwaway TEST keys, made for the disk and deleted after (keep them with `--keys DIR`);
- nothing is checked for reproducibility.

## Running it

It runs as root on Linux with podman, skopeo, zstd, qemu-img, sfdisk, mkfs.vfat and mkfs.btrfs. On the owner's Mac that is the OrbStack machine `rouge-base`, through the shared lock `build/locks/heavy`. It takes about 10 minutes.

```sh
os/tools/swap-kernel \
  --image rouge-test-aarch64.oci.tar.zst \
  --seal-tools seal-tools-aarch64.tar.zst \
  --kernel Image \
  --modules modules/ \
  --out disk.qcow2
```

Inputs:

- `--image`: our image, unsigned, as CI uploads it (the artifact `image-ARCH` of a base run holds `rouge-test-ARCH.oci.tar.zst`). The file is copied, not consumed. A podman reference that is already loaded works too.
- `--seal-tools`: `seal-tools-ARCH.tar.zst` from the same artifact, or that tree unpacked.
- `--kernel`: the kernel's boot image. On arm64 an `Image` or an EFI zboot `vmlinuz.efi`; it must start as an EFI program (`EFI_STUB`).
- `--modules`: the modules tree as `make modules_install` writes it, `DIR/<release>/` or `DIR/lib/modules/<release>/`, one release only.
- `--kit` (optional): the relink kit our kernel element records. Only for a kernel built with our configuration (an empty certificate slot and `MODULE_SIG_FORCE`). With it, the module certificate goes into the kernel and every module is signed, as for our own images.
- `--karg ARG`, `--drop-karg ARG`: add or remove a kernel argument. They go into the UKI's signed command line.
- `--required FILE`: the list of storage modules the initramfs must hold. The default is `os/files/bootc/initramfs-required-ARCH`. For a kernel without our kit, the default list is cut to the drivers your kernel ships as modules (a driver built in, or absent, cannot be in the initramfs), and the tool prints what it cut.
- `--dev-key FILE.pub`: SSH public keys for the TEST/dev image's development door, written to the disk's ESP as `loader/credentials/rouge.dev.authorized_keys.cred`, as `os/tools/mac-vm` does ([dev-image.md](dev-image.md)). Without it the disk starts the same, with no key; the serial console still logs in.
- `--signed-modules`: your modules are signed by a key your kernel itself trusts (its build key, `CONFIG_MODULE_SIG_ALL`). Then `module.sig_enforce=1` and `lockdown=integrity` are kept.
- `--size`: the disk's size (default 32G).

The disk then starts in QEMU like any of ours (see [mac-vm.md](mac-vm.md) on a Mac).

### A kernel without our signing kit

Our sealing step signs modules only with our kit. Without it, your modules go into the image as they are: sealing neither signs them nor strips their signatures.

- If your build signed them with a key built into your kernel, pass `--signed-modules`. The kernel arguments keep `module.sig_enforce=1` and `lockdown=integrity`, and enforcement holds: a module not signed by that key does not load. (Seen with the Mac project's kernel: `sig_enforce` is `Y`, every loaded module names the build's key as signer.)
- If they are not signed, the tool drops `module.sig_enforce=1` and `lockdown=integrity` from the kernel arguments, and says so in capitals. A disk made that way is not a secured image.

## What our user space needs from a kernel

Before it builds anything, the tool reads the kernel's configuration and checks it against `os/tools/kernel-required-options`. It reads the configuration embedded in the kernel (`IKCONFIG`), or the `config` file in the modules tree. A missing "need" option stops it, with the list. You can run the check alone:

```sh
os/tools/kernel-check Image          # or a .config file
```

The list, with the reason for each option, is in `os/tools/kernel-required-options`. In short:

- **Start-up:** `EFI`, `EFI_STUB`, `BLK_DEV_INITRD`, `RD_ZSTD`, `EFI_PARTITION`. Also what systemd needs: `DEVTMPFS`, `TMPFS` with ACLs and xattrs, `AUTOFS_FS`, `FHANDLE`, `CGROUPS`, `MEMCG`, `CGROUP_BPF`, `BPF_SYSCALL`, `SECCOMP_FILTER`, the namespaces with `USER_NS`, `INOTIFY_USER`, `SIGNALFD`, `TIMERFD`, `EPOLL`, `UNIX`.
- **The root:** `BTRFS_FS` with `BTRFS_FS_POSIX_ACL`; `EROFS_FS` with `EROFS_FS_XATTR` and `EROFS_FS_SECURITY`; `OVERLAY_FS`; `FS_VERITY`; `BLK_DEV_LOOP`; `CRYPTO_SHA512` and `CRYPTO_SHA256`. For the EFI system partition: `VFAT_FS`, `NLS_CODEPAGE_437`, `NLS_ISO8859_1`. btrfs, erofs and overlay may be modules: the initramfs carries them.
- **Accounts:** `BLK_DEV_DM`, `DM_CRYPT`, `CRYPTO_AES`, `CRYPTO_XTS`, `CRYPTO_USER_API_HASH`, `CRYPTO_USER_API_SKCIPHER`, `KEYS`.
- **Memory:** `SWAP`, `ZRAM`, `ZRAM_BACKEND_ZSTD`.
- **Apps:** `FUSE_FS`.
- **Programs kept apart:** `SECURITY_YAMA`, with yama in `CONFIG_LSM` (only a parent may attach to a running program).
- **Hardware:** `USB_UAS` (as a module, it must be in the initramfs for a root on such a drive) and the wired network drivers `TIGON3` and `AQTION`.
- **Wanted, not required:** `ZSWAP`, `SECURITY_LOCKDOWN_LSM`, `MODULE_SIG`, a TPM driver (`TCG_TPM` with `TCG_TIS` or `TCG_CRB`), `PSTORE` and `EFI_VARS_PSTORE` for crash logs, the virtio drivers in a VM, `IKCONFIG_PROC`, `DEBUG_INFO_BTF`, `BPF_LSM` and, on arm64, `DYNAMIC_FTRACE_WITH_DIRECT_CALLS` (systemd's BPF LSM programs: without BTF they do not load, without the trampolines they load but do not attach).
- **For podman's default network:** `TUN`, `NETFILTER`, `NF_TABLES` with `NFT_CT`, `NFT_NAT`, `NFT_MASQ`, `NFT_FIB_INET` (and IPv4, IPv6), `NFT_REJECT` (and inet), `NFT_LIMIT`, `NF_CONNTRACK_MARK` (netavark's `ct mark` rules), `VETH`, `BRIDGE`. Without the fib and reject expressions, `podman run` fails with "nftables error ... Could not process rule"; `--network none` and `--network host` still work.
- **A clock:** an RTC driver for the machine (`RTC_DRV_PL031` on QEMU's virt machine, `RTC_DRV_EFI` from the firmware). Without one the system starts at the build's time, and every TLS connection fails (certificates "not yet valid") until the time is set.

## The kernel arguments

The image sets these (in `/usr/lib/bootc/kargs.d`); sealing writes them into the UKI's signed command line:

- `rw rootflags=subvol=@os`: the root is the `@os` subvolume of the btrfs partition;
- `rd.shell=0 rd.emergency=reboot`: no shell in the initramfs; a failure reboots;
- `systemd.volatile=state` (TEST image only): `/etc` and `/var` in memory;
- `lockdown=integrity module.sig_enforce=1`: dropped for a kernel without our kit, above;
- `composefs.digest=v1-sha512-12:<digest>` and `composefs=<id>`: written by sealing; the root is the composefs image with this digest, and every file is checked against it;
- `intel_iommu=on` (x86_64): a device reaches only the memory its driver gave it; a kernel without the option ignores it;
- `preempt=full`: a woken thread runs at once;
- the console and `panic=10`.

There is no `root=`.

## How the root is found

The initramfs uses systemd's GPT auto-discovery. The boot loader (systemd-boot, or the UKI's own stub if no loader did) writes the EFI variable `LoaderDevicePartUUID`: the EFI system partition it started from. The initramfs looks on that disk for the partition whose type is the Discoverable Partitions root type for the architecture (aarch64: `b921b045-1df0-41c3-af44-4c6f280d3fae`; x86_64: `4f68bce3-e8cd-4db1-96e7-fbcaf984b709`). It mounts its `@os` subvolume, then the composefs image on it.

So the root is found only when the kernel is started through UEFI firmware. A direct kernel start, without firmware (QEMU's `-kernel`, or the direct Linux boot of Apple's Virtualization framework), sets no EFI variable. The initramfs then does not know which disk to look on, and the UKI and its command line are not used at all. Such a start needs:

- the kernel and the initramfs taken out of the UKI (its `.linux` and `.initrd` sections);
- its own command line: everything above, plus a `root=` (for example `root=PARTLABEL=root`, the label our disk tool gives the root partition).

This is worked out, not tried. Apple's Virtualization framework also has an EFI boot loader. Started that way, it uses the same path as any PC.

## Disks for 4 KiB and 16 KiB kernels

One disk layout serves 4 KiB and 16 KiB page kernels if every on-disk block is 4 KiB:

- **btrfs sectors: 4 KiB.** A 16 KiB kernel reads them (btrfs's subpage support). A 4 KiB kernel refuses btrfs with 16 KiB sectors unless built with `BTRFS_EXPERIMENTAL`. Our three `mkfs.btrfs` calls pass `--sectorsize 4096`: the root, each account's folder, the machine area.
- **erofs blocks and fs-verity blocks: 4 KiB.** Both must be no larger than the page, and a verity block no larger than the file system's block. Our composefs images and their verity are 4 KiB already.
- **Swap on disk and hibernation** belong to one page size: a swap area made under one kernel must be made again under a kernel of another page size. zram is made at every start and has no such issue.

Our user space has no other page-size dependence. All its programs are linked with 64 KiB segment alignment, and none carries jemalloc. Programs from outside can have one: Flatpak apps that bundle a jemalloc built for 4 KiB pages crash on 16 KiB, and 32-bit ARM programs do not run (a 16 KiB kernel has no `COMPAT`).

## Without a TPM

What is known today, from the image's own scripts (spec 21 section 7.3 has the design):

- the machine ID is derived from the TPM in the initramfs; without one it is kept on the `@machine` subvolume, made at the first start ([sealing.md](sealing.md) section 2.3);
- the machine area (the encrypted volume for the machine's shared settings and the account cards) is keyed by the TPM; without one it is neither made nor opened ("no TPM-less mode yet");
- the account service requires the machine area, so without a TPM it does not start, and no account can sign in;
- the rest starts: the root, composefs and its verity do not need a TPM.

Macs have no TPM as PCs do; how our design applies to them is open question Q114.
